"""Phone console on ZERO. Only the mobile, AI and existing manual-control APIs are exposed."""
import argparse
import contextlib
import hashlib
import hmac
import json
import mimetypes
import os
import re
import secrets
import signal
import time
from http.cookies import SimpleCookie, CookieError
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit, parse_qs

from release_identity import CONSOLE_VERSION

ROOT = Path(__file__).resolve().parent
COOKIE = 'microduck_session'
COOKIE_AGE = 90 * 86400
SHARED_ASSETS = {'camera.js', 'ai-panel.js', 'control-session.js', 'audio-level.js', 'messages.js'}
AI_COMMANDS = {
    'configure': 'configure', 'voices': 'set_voices', 'voice': 'set_voice',
    'start': 'start', 'stop': 'stop', 'audio': 'set_audio', 'speech': 'set_speech',
    'camera-mode': 'set_camera_mode', 'commit': 'commit_input', 'vision': 'inspect_scene',
    'skills': 'load_skills',
}


def _mac(key, value):
    return hmac.new(key.encode('ascii'), value.encode('ascii'), hashlib.sha256).hexdigest()


def _session(key):
    value = f'{int(time.time()) + COOKIE_AGE}.{secrets.token_hex(16)}'
    return value + '.' + _mac(key, 'session.' + value)


def _valid_cookie(key, header):
    jar = SimpleCookie()
    try:
        jar.load(header)
        token = jar[COOKIE].value
        expiry, ident, sig = token.split('.')
        if not re.fullmatch('[a-f0-9]{32}', ident) or not expiry.isascii() or not expiry.isdigit():
            return None
        if int(expiry) > time.time() and hmac.compare_digest(sig, _mac(key, 'session.' + expiry + '.' + ident)):
            return ident
    except (CookieError, KeyError, ValueError, TypeError):
        pass
    return None


class RequestError(ValueError):
    def __init__(self, message, status):
        super().__init__(message)
        self.status = status


def make_server(address, robot, ai, key):
    from mobile_discovery import read_json, RUNTIME
    if not key or not key.isascii():
        raise ValueError('设备会话密钥为空或格式无效')

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass  # Systemd captures startup/errors. A live joystick is not an access log.

        def reply(self, value, status=200, mime='application/json', headers=()):
            data = value if isinstance(value, bytes) else json.dumps(value, ensure_ascii=False, allow_nan=False).encode()
            self.send_response(status)
            self.send_header('Content-Type', mime + ('; charset=utf-8' if mime.startswith('text/') or mime == 'application/json' else ''))
            self.send_header('Content-Length', str(len(data)))
            self.send_header('Cache-Control', 'no-store')
            self.send_header('X-Content-Type-Options', 'nosniff')
            self.send_header('X-Frame-Options', 'DENY')
            self.send_header('Referrer-Policy', 'no-referrer')
            self.send_header('Content-Security-Policy', "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; media-src 'self' blob:; connect-src 'self' ws: wss:; base-uri 'none'; frame-ancestors 'none'")
            for name, val in headers:
                self.send_header(name, val)
            self.end_headers()
            self.wfile.write(data)

        def identity(self):
            auth = self.headers.get('Authorization', '')
            if auth.startswith('Bearer ') and secrets.compare_digest(auth[7:].encode(), key.encode()):
                return 'desktop'
            return _valid_cookie(key, self.headers.get('Cookie', ''))

        def owner(self, identity, payload):
            client = payload.get('client', '')
            if not isinstance(client, str) or not re.fullmatch(r'[A-Za-z0-9_-]{8,80}', client):
                raise RequestError('手柄会话编号无效，请重新打开此页', 400)
            return _mac(key, identity + '.' + client)[:40]

        def read_json(self):
            if self.headers.get_content_type() != 'application/json' or self.headers.get('Transfer-Encoding'):
                raise RequestError('请求需要 JSON', 415)
            size = int(self.headers.get('Content-Length', '0'))
            if not 0 < size <= 64 * 1024:
                raise RequestError('请求大小无效', 400)
            self.connection.settimeout(15)
            obj = json.loads(self.rfile.read(size))
            if not isinstance(obj, dict):
                raise RequestError('请求需要 JSON 对象', 400)
            return obj

        def do_POST(self):
            self.dispatch(True)

        def do_GET(self):
            self.dispatch(False)

        def dispatch(self, post):
            try:
                self.route(post)
            except (BrokenPipeError, ConnectionResetError, ConnectionAbortedError):
                self.close_connection = True
            except Exception as exc:
                status = getattr(exc, 'status', 400 if isinstance(exc, ValueError) else 503)
                with contextlib.suppress(OSError):
                    self.reply({'error': str(exc) or type(exc).__name__}, status)

        def stream(self, events, ai_events=False):
            self.send_response(200)
            self.send_header('Content-Type', 'text/event-stream; charset=utf-8')
            self.send_header('Cache-Control', 'no-store')
            self.send_header('X-Accel-Buffering', 'no')
            self.end_headers()
            self.connection.settimeout(12)
            try:
                for row in events:
                    if row is None:
                        frame = ': keepalive\n\n'
                    else:
                        prefix = ''
                        if ai_events:
                            prefix = 'event: audio\n' if row.get('kind') == 'assistant_audio_replay' else 'id: %s\n' % row['id']
                        frame = prefix + 'data: ' + json.dumps(row, ensure_ascii=False, allow_nan=False) + '\n\n'
                    self.wfile.write(frame.encode())
                    self.wfile.flush()
            except (OSError, ValueError):
                self.close_connection = True
            finally:
                if hasattr(events, 'close'):
                    events.close()

        def route(self, post):
            url = urlsplit(self.path)
            path = url.path
            query = parse_qs(url.query)
            if not post and path == '/api/mobile/health':
                return self.reply({'ready': True, 'version': CONSOLE_VERSION})
            if not path.startswith('/api/'):
                if post:
                    raise RequestError('该地址不接受写入', 405)
                if path in ('/', '/mobile', '/mobile/'):
                    asset = ROOT / 'static/mobile/index.html'
                elif path.lstrip('/') in SHARED_ASSETS:
                    asset = ROOT / 'static' / path.lstrip('/')
                elif path.startswith('/mobile/'):
                    folder = ROOT / 'static/mobile'
                    asset = (folder / path.removeprefix('/mobile/')).resolve()
                    if not asset.is_relative_to(folder):
                        raise RequestError('文件不存在', 404)
                else:
                    raise RequestError('文件不存在', 404)
                if not asset.is_file():
                    raise RequestError('文件不存在', 404)
                mime = 'text/javascript' if asset.suffix == '.js' else mimetypes.guess_type(str(asset))[0]
                return self.reply(asset.read_bytes(), mime=mime or 'application/octet-stream')
            origin = self.headers.get('Origin')
            if origin and origin not in ('http://' + self.headers.get('Host', ''), 'https://' + self.headers.get('Host', '')):
                raise RequestError('该请求来自其他网页，请在鸭鸭中控内操作', 403)
            identity = self.identity()
            local_ip = self.connection.getsockname()[0]
            if not post and path == '/api/mobile/hello':
                import socket
                # Opening the page starts a browser session. Keep the desktop bearer private.
                host = urlsplit('//' + self.headers.get('Host', '')).hostname
                if host != local_ip and not (host == 'localhost' and local_ip == '127.0.0.1'):
                    raise RequestError('请用鸭子的数字 IP 打开手机中控。', 403)
                headers = []
                if not identity:
                    token = _session(key)
                    headers.append(('Set-Cookie', f'{COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={COOKIE_AGE}'))
                is_setup = (local_ip == '10.42.0.1' and
                            read_json(RUNTIME / 'discovery-net.json').get('mode') != 'client')
                return self.reply({'setup_hotspot': is_setup, 'hostname': socket.gethostname(),
                                   'addresses': [local_ip], 'port': self.server.server_port}, headers=headers)
            if not identity:
                raise RequestError('网页会话已过期，请刷新页面。', 401)
            if post:
                data = self.read_json()
                if path == '/api/mobile/release':
                    owner = self.owner(identity, data)
                    if 'seq' in data:
                        return self.reply(robot.control(owner, {'action':'webpad_close', 'seq':data['seq']}))
                    robot.release(owner)
                    return self.reply({'accepted':True})
                if path == '/api/mobile/control':
                    owner = self.owner(identity, data)
                    data.pop('client', None)
                    return self.reply(robot.control(owner, data))
                if path == '/api/ai/pause-for-maintenance' and identity == 'desktop':
                    with ai.mutation_lock:
                        running = bool(ai.worker and ai.worker.is_alive())
                        if running:
                            ai.stop()
                    return self.reply({'stopped':running})
                if path == '/api/mobile/shutdown':
                    return self.reply(robot.shutdown())
                if path.startswith('/api/ai/'):
                    action = path.removeprefix('/api/ai/')
                    if action in AI_COMMANDS:
                        method = getattr(ai, AI_COMMANDS[action])
                        value = method() if action in ('start','stop','commit','skills') else method(data)
                        return self.reply({'skills':value} if action == 'skills' else value)
            else:
                if path == '/api/mobile/status':
                    return self.reply(robot.status())
                if path == '/api/mobile/status/stream':
                    return self.stream(robot.status_stream())
                if path == '/api/mobile/skills':
                    return self.reply(robot.skills())
                if path == '/api/ai/status':
                    return self.reply(ai.status())
                if path == '/api/ai/devices':
                    return self.reply(ai.audio_devices())
                if path == '/api/ai/vision/frame':
                    frame = ai.get_vision_frame(query.get('id', [''])[0])
                    if frame is None:
                        raise RequestError('该照片已过期或尚未收到', 404)
                    return self.reply(frame, mime='image/jpeg' if frame.startswith(b'\xff\xd8') else 'image/png')
                if path == '/api/ai/log':
                    limit = int(query.get('limit', ['200'])[0])
                    return self.reply(ai.tail(max(0, int(query.get('after',['0'])[0])), min(400, max(1,limit))))
                if path == '/api/ai/log/download':
                    return self.reply(ai.trace_file.read_bytes(), mime='application/x-ndjson', headers=[('Content-Disposition','attachment; filename="AI-dialogue.jsonl"')])
                if path == '/api/ai/stream':
                    cursor = query.get('after', ['0'])[0]
                    resume = self.headers.get('Last-Event-ID', '')
                    if resume.isdigit():
                        cursor = resume
                    expected = query.get('instance_id', [''])[0]
                    if expected and expected != ai.instance_id:
                        cursor = '0'
                    return self.stream(ai.stream(max(0,int(cursor))), ai_events=True)
            raise RequestError('没有此接口', 404)

    server = ThreadingHTTPServer(address, Handler)
    server.daemon_threads = True
    return server


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--port', type=int, default=8091)
    parser.add_argument('--bind', default='0.0.0.0')
    parser.add_argument('--state-dir', type=Path, default=Path(os.environ.get('MICRODUCK_MOBILE_STATE_DIR','/var/lib/microduck-mobile')))
    args = parser.parse_args()
    from zero_robot import ZeroRobot
    from zero_ai_host import ZeroAIHost
    from zero_identity import device_key
    key = device_key(args.state_dir)
    robot = ZeroRobot()
    ai = ZeroAIHost(robot, state_dir=args.state_dir)
    server = make_server((args.bind, args.port), robot, ai, key)
    def stop(signum, frame):
        raise KeyboardInterrupt
    signal.signal(signal.SIGTERM, stop)
    try:
        robot.start_desktop_bridge()
        print(f'kissqyduck 手机中控 {CONSOLE_VERSION} · {args.bind}:{args.port}', flush=True)
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()
        ai.close()
        robot.close()


if __name__ == '__main__':
    main()
