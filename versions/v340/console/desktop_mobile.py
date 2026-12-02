"""The desktop is a client of ZERO's shared AI, over one SSH forward per connection."""
import contextlib
import http.client
import json
import queue
import socket
import subprocess
import tempfile
import threading
from urllib.parse import urlsplit

from controls import ControlError
from process_lifecycle import spawn_process, retire_process
from ssh_connect import ssh_command, ssh_process_options

AI_READ = {'status', 'devices', 'stream', 'vision/frame', 'log', 'log/download'}
AI_WRITE = {'configure','voices','voice','start','stop','audio','speech','camera-mode','commit','vision','skills'}


class DesktopMobile:
    def __init__(self, connection, installer):
        self.connection, self.installer = connection, installer
        self.lock = threading.RLock()
        self.tunnel = self.generation = self.port = self.key = None
        self.info_lock = threading.Lock()
        self.metadata = self.metadata_generation = None

    def _identity(self):
        conn = self.connection
        if not conn.active or conn.stop.is_set():
            raise ControlError('请先通过 SSH 连接 ZERO，再打开共享 AI。', 503)
        return conn.target, conn.stop

    def remember(self, info, generation):
        with self.lock:
            if generation.is_set() or self.connection.stop is not generation:
                raise ControlError('ZERO 连接已切换，请重新打开手机中控入口。',409)
            if self.generation is not generation or info.get('key') != self.key or not info.get('running'):
                self._close_locked()
            self.metadata, self.metadata_generation = (info if info.get('running') else None), generation

    def _close_locked(self):
        p, self.tunnel = self.tunnel, None
        self.key = self.port = self.generation = None
        if p:
            retire_process(p)

    def close(self):
        # Closing the desktop tunnel never sends stop to the ZERO service.
        with self.lock:
            self._close_locked()
            self.metadata = self.metadata_generation = None

    def _open(self, target, generation, info):
        if not info.get('installed'):
            raise ControlError('当前 ZERO 尚无共享 AI 应用，可从系统维护升级；R4 镜像已预装。', 503)
        if not info.get('running'):
            raise ControlError(info.get('error') or info.get('message') or 'ZERO 的共享 AI 服务未运行，可在系统维护中升级。', 503)
        key = info.get('key')
        if not key:
            raise ControlError('未能从 ZERO 读取共享 AI 的设备凭据，请重连 SSH 后再试。', 503)
        with socket.socket() as reservation:
            reservation.bind(('127.0.0.1', 0))
            port = reservation.getsockname()[1]
        argv = ssh_command(target)
        forward = f"127.0.0.1:{port}:127.0.0.1:{int(info.get('port',8091))}"
        # SSH starts the remote shell only after binding this forward. Its blocking
        # built-in read keeps one channel alive with no per-request remote process.
        cmd = argv[:-1] + ['-o','ExitOnForwardFailure=yes','-L',forward,argv[-1],
                            "printf 'mobile-forward-ready\\n'; read -r end"]
        with tempfile.TemporaryFile() as errors:
            proc = spawn_process(cmd, **ssh_process_options(target), stdin=subprocess.PIPE,
                                 stdout=subprocess.PIPE, stderr=errors)
            forward_ready = queue.Queue(1)
            def receive():
                try: forward_ready.put(proc.stdout.readline(128))
                except OSError: forward_ready.put(b'')
            threading.Thread(target=receive, daemon=True).start()
            try:
                try: line = forward_ready.get(timeout=15)
                except queue.Empty: raise ControlError('建立共享 AI 的 SSH 转发超时，请检查 ZERO 连接。', 504) from None
                if line.strip() != b'mobile-forward-ready':
                    errors.seek(0)
                    detail = errors.read(1500).decode(errors='replace').strip()
                    raise ControlError('建立共享 AI 的 SSH 转发失败：' + (detail or 'SSH 提前结束'),503)
                if generation.is_set():
                    raise ControlError('ZERO 连接已切换，本次请求未发出。',409)
                self.tunnel, self.generation, self.port, self.key = proc, generation, port, key
            except BaseException:
                retire_process(proc)
                raise

    def _address(self):
        target, generation = self._identity()
        with self.lock:
            if self.generation is generation and self.tunnel and self.tunnel.poll() is None:
                return self.port, self.key, generation
        with self.info_lock:
            with self.lock:
                info = self.metadata if self.metadata_generation is generation else None
            if info is None:
                # Do not hold our tunnel lock across an SSH management RPC.
                info = self.installer.info()
                self.remember(info, generation)
        with self.lock:
            if generation.is_set() or info.get('target', target) != target:
                raise ControlError('ZERO 连接已切换，本次请求未发出。',409)
            if self.generation is not generation or not self.tunnel or self.tunnel.poll() is not None:
                self._close_locked()
                self._open(target,generation,info)
            return self.port, self.key, generation

    @contextlib.contextmanager
    def request(self, method, path, data=None, last_id=None, expected=None):
        port, key, generation = self._address()
        if expected is not None and generation is not expected:
            raise ControlError('ZERO 连接已切换，本次请求未发出。',409)
        conn = http.client.HTTPConnection('127.0.0.1', port, timeout=35)
        headers = {'Authorization': 'Bearer ' + key}
        if data is not None:
            headers['Content-Type'] = 'application/json'
            data = json.dumps(data,ensure_ascii=False,allow_nan=False).encode()
        if last_id and last_id.isdigit():
            headers['Last-Event-ID'] = last_id
        try:
            if generation.is_set():
                raise ControlError('ZERO 连接已切换，本次请求未发出。',409)
            conn.request(method,path,body=data,headers=headers)
            res = conn.getresponse()
            yield res, generation
        except (OSError,http.client.HTTPException) as exc:
            message = ('共享 AI 读取中断，请刷新 AI 页面。' if method == 'GET' else
                       '共享 AI 连接中断，操作结果未确认，未自动重发。请刷新 AI 页面查看状态。')
            raise ControlError(f'{message} 连接错误：{exc}', 502) from exc
        finally:
            conn.close()

    def _upgrade_state(self):
        job = self.installer.service.job
        if job and job.get('action') == 'upgrade-service':
            return job['at'], job.get('status')
        return None, None

    def proxy(self, handler, path, data=None):
        name = urlsplit(path).path.removeprefix('/api/ai/')
        if name not in (AI_WRITE if data is not None else AI_READ):
            return handler.reply({'error':'没有此 AI 接口'},404)
        session = self.connection.stop
        before = self._upgrade_state() if data is None else (None, None)
        try:
            with self.request('POST' if data is not None else 'GET', path, data,
                              handler.headers.get('Last-Event-ID')) as (res, generation):
                if name == 'stream' and res.status == 200:
                    handler.send_response(200)
                    handler.send_header('Content-Type','text/event-stream; charset=utf-8')
                    handler.send_header('Cache-Control','no-store')
                    handler.end_headers()
                    try:
                        while not generation.is_set():
                            line = res.readline(256 * 1024)
                            if not line:break
                            handler.wfile.write(line)
                            if line == b'\n':handler.wfile.flush()
                    except (OSError, http.client.HTTPException):
                        handler.close_connection = True
                    return
                body, status = res.read(), res.status
                mime = res.getheader('Content-Type','application/json').split(';')[0]
        except ControlError as exc:
            if (data is None and self.connection.stop is session and not session.is_set()
                    and isinstance(exc.__cause__, (OSError, http.client.HTTPException))):
                at, state = self._upgrade_state()
                if before[1] == 'running' or (at is not None and (state == 'running' or at != before[0])):
                    return handler.reply({'code':'ai_upgrade_in_progress', 'upgrade_at':at or before[0],
                                          'error':'升级结束后会自动恢复共享 AI 连接。'},503)
            return handler.reply({'error':str(exc)},exc.status)
        return handler.reply(body, status, mime,
                             attachment='AI-dialogue.jsonl' if name=='log/download' and status==200 else None)

    def pause_for_maintenance(self):
        with self.lock:
            generation = self.connection.stop
            known = self.metadata_generation is generation and bool((self.metadata or {}).get('running'))
        if known and not generation.is_set():
            # One explicit maintenance transition. Never start an AI session here.
            with self.request('POST','/api/ai/pause-for-maintenance',{},expected=generation) as (r,_):
                result = json.load(r)
                if r.status != 200:raise ControlError(result.get('error','未能停止共享 AI'),r.status)
