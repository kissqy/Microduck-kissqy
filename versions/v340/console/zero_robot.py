"""One on-demand view of robotd, and one manual input owner for both browsers on ZERO."""
from contextlib import closing
import hashlib
import json
import os
from pathlib import Path
import queue
import re
import secrets
import socket
import socketserver
import struct
import threading
import time

from controls import Controller, ControlError, Transport
from management_profile import PROFILE
from mobile_discovery import read_status as discovery_status
from raw_telemetry import MAX_FRAME, Mirror, json_object
from remote_input import Robot, fallback_address
from telemetry import Store, number


INPUT_SOCKET = '/run/microduck-mobile/input.sock'
AI_RPC = frozenset(('robot.skills', 'robot.policies', 'robot.do', 'robot.move',
                    'robot.head', 'robot.pose', 'robot.mouth'))


def read_json(reader):
    line = reader.readline(262145)
    if not line.endswith(b'\n') or len(line) > 262144:
        raise ValueError('本机服务回包不完整')
    return json_object(line)


class LocalStore(Store):
    """A single native stream only while a caller needs measurements."""
    def __init__(self, path, tof_path):
        super().__init__('service', control_enabled=True)
        self.path, self.tof_path = path, tof_path
        self.cv = threading.Condition()
        self.raw_thread = self.peer = None
        self.expires = self.fast_until = self.retry_after = 0.
        self.version = self.viewers = 0
        self.frame_at = None
        self.request_frame = False
        self.ready = self.closed = False
        self.problem = ''
        self.tof_lock = threading.Lock()

    def demand(self, fast=False, wait=.65, fresh=False):
        with self.cv:
            now = time.monotonic()
            if self.closed:
                return
            self.expires = now + 3
            if fast:
                self.fast_until = now + .8
            previous = self.frame_at
            need_new = fresh and (previous is None or now - previous >= .25)
            if need_new:
                self.request_frame = True
            if self.raw_thread is None and now >= self.retry_after:
                self.ready = False
                self.raw_thread = threading.Thread(target=self._read_raw, name='mobile-robot-snapshot', daemon=True)
                self.raw_thread.start()
            if self.raw_thread is not None and (not self.ready or need_new):
                self.cv.wait_for(lambda: self.closed or self.raw_thread is None or
                                 (self.ready and (not need_new or self.frame_at != previous)), timeout=wait)

    def _read_raw(self):
        error = ''
        try:
            with socket.socket(socket.AF_UNIX) as peer:
                with self.cv:
                    if self.closed: return
                    self.peer = peer
                peer.settimeout(3)
                peer.connect(self.path)
                peer.sendall(b'{"jsonrpc":"2.0","id":1,"method":"robot.rawSubscribe","params":{}}\n')
                with peer.makefile('rb') as reader:
                    ack = read_json(reader)
                    result = ack.get('result') or {}
                    if (ack.get('id') != 1 or result.get('accepted') is not True
                            or result.get('schema') != 'r17.raw.v1' or result.get('framing') != 'u32le'):
                        raise ValueError('固件未提供原始遥测')
                    mirror = Mirror(self.ingest)
                    decoded = 0.
                    while True:
                        with self.cv:
                            if self.closed or not self.viewers and time.monotonic() >= self.expires: return
                        header = reader.read(4)
                        if len(header) != 4: raise EOFError('机器人遥测已断开')
                        size, = struct.unpack('<I', header)
                        if not 1 < size <= MAX_FRAME: raise ValueError('遥测帧长度无效')
                        body = reader.read(size)
                        if len(body) != size: raise EOFError('机器人遥测帧不完整')
                        now = time.monotonic()
                        if body[0] == 2:
                            interval = .096 if self.request_frame or now <= self.fast_until else .85
                            if now - decoded < interval: continue
                            decoded = now
                        mirror.accept(header + body)
                        with self.cv:
                            if body[0] == 2:
                                self.frame_at, self.request_frame = now, False
                                self.ready = True
                            self.problem = ''
                            self.version += 1
                            self.cv.notify_all()
        except (OSError, ValueError, EOFError) as exc:
            error = f'robotd {self.path} · {exc}'
        finally:
            self.ingest({'channel':'robotd_stream','data':{'status':'waiting'}})
            with self.cv:
                self.peer = self.raw_thread = None
                self.frame_at, self.request_frame = None, False
                self.ready = False
                self.problem = error
                if error: self.retry_after = time.monotonic() + 2
                self.version += 1
                self.cv.notify_all()

    def snapshot(self, record=False):
        self.demand(fast=True)
        # The browsers own history. Continuous onboard recording would duplicate it.
        return super().snapshot(record=False)

    def wait_for_state(self, stamp, timeout, cancelled):
        self.demand(fast=True, wait=0)
        with self.cv:
            def changed():
                with self.lock:
                    current = (self.data.get('state') or {}).get('t_ns')
                return self.closed or cancelled() or self.raw_thread is None or current != stamp
            return self.cv.wait_for(changed, timeout=timeout)

    def notify_waiters(self):
        with self.cv: self.cv.notify_all()

    def tof_snapshot(self):
        with self.tof_lock:
            with self.lock:
                last = self.channels['tof']['at']
            if last is None or time.monotonic() - last > .25:
                try:
                    with socket.socket(socket.AF_UNIX) as peer:
                        peer.settimeout(.8)
                        peer.connect(self.tof_path)
                        peer.sendall(b'{"jsonrpc":"2.0","id":1,"method":"tof.stream","params":{}}\n')
                        with peer.makefile('rb') as reader:
                            ack = read_json(reader)
                            if ack.get('id') != 1 or (ack.get('result') or {}).get('accepted') is not True:
                                raise ValueError('测距订阅未获接受')
                            row = read_json(reader)
                            if row.get('method') != 'tof.frame' or not isinstance(row.get('params'), dict):
                                raise ValueError('没有新的测距帧')
                            self.ingest({'channel':'tof','data':row['params']})
                except (OSError, ValueError) as exc:
                    self.ingest({'channel':'tof','error':str(exc)})
            return super().snapshot(record=False)

    def close(self):
        with self.cv:
            self.closed = True
            if self.peer:
                try: self.peer.shutdown(socket.SHUT_RDWR)
                except OSError: pass
            worker = self.raw_thread
            self.cv.notify_all()
        if worker:
            worker.join(3)


def interface_ips():
    import fcntl
    result = []
    try: interfaces = socket.if_nameindex()
    except OSError: return result
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as peer:
        for _, name in interfaces:
            try:
                packed = fcntl.ioctl(peer.fileno(), 0x8915, struct.pack('256s', name.encode()[:15]))
                ip = socket.inet_ntoa(packed[20:24])
                if not ip.startswith('127.') and ip not in result: result.append(ip)
            except OSError:
                continue
    return result


def fallback_system():
    # The machine is reachable even if robotd is stopped. Read the kernel's
    # existing values only when the native snapshot has no system report.
    values = {}
    try: values['uptime_s'] = float(Path('/proc/uptime').read_text().split()[0])
    except (OSError, ValueError, IndexError): pass
    temps = []
    for path in Path('/sys/class/thermal').glob('thermal_zone*/temp'):
        try: temps.append(float(path.read_text()) / 1000)
        except (OSError, ValueError): pass
    values['cpu_temp_c'] = max(temps, default=None)
    return values


def mobile_imu_ready(snap):
    channels = snap['channels']
    bus = snap['bus']
    if channels['bus']['status'] == 'live':
        if bus.get('mode') == 'commissioning':
            if snap['service_sample_fresh'] and isinstance(snap['imu'].get('ready'), bool):
                return snap['imu']['ready']
        else:
            ready = (bus.get('native') or bus).get('imu_ready')
            if isinstance(ready, bool):
                return ready
    if channels['health']['status'] == 'live':
        ready = (snap['health'].get('imu') or {}).get('ready')
        if isinstance(ready, bool):
            return ready
    if channels['state']['status'] == 'live':
        diagnostics = snap['state'].get('diagnostics') or {}
        ready = (diagnostics.get('imu') or {}).get('ready')
        if isinstance(ready, bool):
            return ready
    return None


class LocalTransport(Transport):
    def read_volume(self):
        with self.audio_lock:
            result = self._audio('status')
            self.audio_status = result['audio']
            if not result['accepted']:
                raise ControlError(self.audio_status.get('message') or '扬声器音量未读到', 503)
            return result

    def _audio(self, action, value=None):
        from remote_audio import NativeAudio
        if action == 'set-volume':
            device = NativeAudio(None, initialize=False)
            return {**device.set_volume(value),'audio':device.status()}
        audio = NativeAudio(None).status()
        return {'accepted':audio.get('volume') is not None,'audio':audio}


class ZeroRobot:
    def __init__(self, path='/run/robotd.sock', tof_path='/run/tofd/tof.sock'):
        self.path = path
        self.store = LocalStore(path, tof_path)
        self.controller = Controller(self.store, transport=LocalTransport(socket_path=path))
        self.bridge = None
        self.bridge_thread = None
        self.ips = []
        self.last_wifi_ip = object()
        self.shutdown_lock = threading.Lock()
        self.shutdown_receipt = None
        self.shutdown_at = 0.0

    def shutdown(self):
        from service_rpc import shutdown_request
        from power_control import shutdown
        if not self.shutdown_lock.acquire(blocking=False):
            raise ControlError('关机请求正在提交', 409)
        try:
            if self.shutdown_receipt and time.monotonic() - self.shutdown_at < 20:
                return self.shutdown_receipt
            route = shutdown_request(self.path)
            if route.get('owner') == 'motion' and route.get('accepted') is True:
                result = {'accepted':True, 'shutdown_requested':True, 'shutdown_path':'robot.shutdown',
                          'message':'官方关机请求已接收'}
            elif route.get('owner') == 'robotd':
                result = shutdown('relaxed' if route.get('relaxed') else 'unconfirmed')
            elif route.get('owner') == 'bench-or-idle':
                result = shutdown('bench-or-idle')
            else:
                raise ControlError('未取得关机回执', 503)
            self.shutdown_receipt, self.shutdown_at = result, time.monotonic()
            return result
        finally:
            self.shutdown_lock.release()

    def rpc(self, method, params=None):
        if method not in AI_RPC:
            raise ValueError('该机器人接口未开放')
        robot = Robot(self.path, timeout=8)
        with closing(robot):
            result = robot.request(method, params or {})
        if not isinstance(result, dict):
            raise ValueError('机器人接口回执无效')
        return result

    def skills(self):
        report = self.rpc('robot.skills')
        retired = set(PROFILE.get('retired_skill_names', ()))
        return {**report, 'play_dead_local':True,
                'skills':[row for row in report.get('skills', []) if row.get('name') not in retired],
                'built_in':[name for name in report.get('built_in', []) if name not in retired]}

    def status(self, *, _cached=False):
        if not _cached: self.store.demand(fresh=True)
        snap = Store.snapshot(self.store, record=False)
        bus, system = snap.get('bus') or {}, snap.get('system') or {}
        if not system: system = fallback_system()
        discovery = discovery_status()
        if discovery.get('ip'):
            self.ips = [discovery['ip']]
        elif not _cached or self.last_wifi_ip != discovery.get('ip'):
            self.ips = interface_ips()
        self.last_wifi_ip = discovery.get('ip')
        pad = self.controller.status(snap).get('webpad') or {}
        servos = snap.get('servos') or []
        with self.store.cv:
            online, problem = self.store.ready, self.store.problem
        sample_fresh = online and snap.get('service_sample_fresh') is True
        live = [row for row in servos if row.get('status') == 'live'] if sample_fresh else []
        volts = sorted(value for row in live if (value := number(row.get('voltage_v'))) is not None)
        temps = [value for row in live if (value := number(row.get('temperature_c'))) is not None]
        return {'online':online,'firmware':bus.get('build'),'mode':bus.get('mode'),'phase':bus.get('phase'),
                'timestamp':time.time(),'hostname':system.get('hostname') or socket.gethostname(),
                'ips':self.ips,'discovery':discovery,'cpu_temp_c':system.get('cpu_temp_c'),'cpu_percent':system.get('cpu_percent'),
                'uptime_s':system.get('uptime_s'),'battery_v':volts[len(volts)//2] if volts else None,
                'hottest_servo_c':max(temps, default=None),'servo_online':len(live) if sample_fresh else None,
                'servo_sample_fresh':sample_fresh,'servo_sample_age_ms':snap.get('service_sample_age_ms') if online else None,
                'servo_total':len(servos),'imu_ready':mobile_imu_ready(snap) if online else None,
                'physical_gamepad':pad.get('real_connected'),'input_mode':pad.get('input_mode'),
                'controlled':bool(pad.get('owner') and pad.get('input_active')),
                'message':problem or ('已连接' if online else '等待机器人状态')}

    def status_stream(self):
        store = self.store
        with store.cv:
            store.viewers += 1
        try:
            previous = since = None
            store.demand(fresh=True)
            while not store.closed:
                with store.cv:
                    version, frame_at = store.version, store.frame_at
                row = self.status(_cached=True)
                values = {key:value for key,value in row.items() if key != 'timestamp'}
                if values != previous:
                    previous, since = values, time.monotonic()
                    yield row
                elif time.monotonic() - since >= 12:
                    since = time.monotonic()
                    yield None
                with store.cv:
                    if store.raw_thread is None and not store.ready and store.problem:
                        # The browser reconnects an open system tab via EventSource.
                        # With no attached tab there is no retry or background reader.
                        if not row['online'] and row['message'] == store.problem:
                            return
                        continue
                    if frame_at is None:
                        store.cv.wait_for(lambda: store.closed or store.version != version, timeout=12)
                    else:
                        # Emit directly after a sampled fast frame. A wall-clock paint timer
                        # can outrun the 500 ms feedback window between 850 ms samples.
                        store.cv.wait_for(lambda: store.closed or store.frame_at is None or
                                          store.frame_at >= frame_at + .8, timeout=1.2)
        finally:
            with store.cv:
                store.viewers -= 1
                store.cv.notify_all()

    def control(self, client, payload):
        if not isinstance(client, str) or not re.fullmatch(r'[A-Za-z0-9_-]{8,80}', client):
            raise ControlError('无效网页标识', 400)
        if not isinstance(payload, dict):
            raise ControlError('无效手柄请求', 400)
        request = {**payload, 'client':client}
        action = request.get('action')
        if action == 'get_volume':
            return self.controller.transport.read_volume()
        if action == 'skills':
            return self.skills()
        if action == 'skill':
            return self._skill(client, request)
        if action == 'connect':
            self.store.demand(fast=True, wait=0)
        if action == 'webpad_state':
            started = time.monotonic()
            self.store.demand(fast=True)
            if self.store.problem:
                raise ControlError(self.store.problem, 503)
            if time.monotonic() - started >= .4:
                raise ControlError('输入已过期，请重新操作')
        result = self.controller.handle(request)
        if action == 'connect' and result.get('available') is False:
            raise ControlError(result.get('reason') or '手柄接口未就绪', 503)
        if action == 'webpad_state' and result.get('owner') == client and result.get('input_active') is False:
            # A lost HTTP release after a neutral frame must never leave an idle owner.
            with self.controller.input_lock:
                result = self._release_idle(client, result)
        return result

    def _release_idle(self, client, result):
        ctrl = self.controller
        current = ctrl.transport.pad_status
        if ctrl.ai_input_owner is None and current.get('owner') == client and current.get('input_active') is False:
            return ctrl.transport.call({'action':'webpad_close','owner':client,'context':{'keep_intents':True}})
        return result

    def desktop_input(self, owner, seq, command):
        # The authenticated desktop Controller has already applied its normal
        # firmware readiness and sequence checks. Do not start a second raw
        # subscription or compute a second telemetry snapshot for each stick frame.
        ctrl = self.controller
        action = command['action']
        generation = ctrl.ai_input_generation
        if action == 'state' and ctrl.ai_input_owner is not None:
            raise ControlError('AI 动作正在使用手柄')
        with ctrl.input_lock:
            if ctrl.ai_input_owner is not None or generation != ctrl.ai_input_generation:
                if action == 'close': return ctrl.transport._local_status()
                raise ControlError('AI 动作正在使用手柄')
            if type(seq) is not int or not 0 <= seq <= 2**53:
                raise ValueError('无效请求序号')
            ctrl.sequences.accept((owner, 'input'), seq)
            if action == 'state':
                result = ctrl.transport.call({'action':'webpad_state','owner':owner,'frame':command.get('frame'),
                                               'context':command.get('context') or {}})
                return self._release_idle(owner, result) if result.get('accepted') else result
            return ctrl.transport.call({'action':'webpad_close','owner':owner,'context':command.get('context') or {}})

    def _skill(self, client, payload):
        name, seq = payload.get('skill'), payload.get('seq')
        if not isinstance(name, str) or not re.fullmatch('[a-z][a-z0-9_]{1,63}', name):
            raise ControlError('动作名称无效', 400)
        if name in PROFILE.get('retired_skill_names', ()) or type(seq) is not int or not 0 <= seq <= 2**53:
            raise ControlError('动作或序号无效', 400)
        ctrl = self.controller
        generation = ctrl.ai_input_generation
        if ctrl.ai_input_owner is not None or not ctrl.input_lock.acquire(blocking=False):
            raise ControlError('控制输入正在使用，请稍后操作')
        try:
            if ctrl.ai_input_owner is not None or generation != ctrl.ai_input_generation:
                raise ControlError('AI 动作正在使用手柄')
            key = (client,'input')
            with ctrl.sequences.protect(key):
                ctrl.sequences.accept(key, seq)
                with ctrl.transport.write_lock:
                    ctrl.transport._open_input()
                    if name == 'play_dead':
                        # The phone now owns an active input even before its HTTP reply arrives.
                        ctrl.transport.input_prepared = False
                    result = ctrl.transport.input_channel.request({'action':'skill','owner':client,'skill':name})
            if result.get('accepted') is not True:
                raise ControlError(result.get('reason') or '动作未被接受')
            return result
        finally:
            ctrl.input_lock.release()

    def release(self, client):
        self.controller.release_owner(client)
        return {'accepted':True}

    def start_desktop_bridge(self, path=INPUT_SOCKET):
        if path == INPUT_SOCKET:
            # Release a desktop SSH helper that was already driving when
            # this service was installed. An unconfirmed transfer cannot drive.
            with socket.socket(socket.AF_UNIX) as old:
                old.settimeout(2)
                try: old.connect(fallback_address(self.path))
                except ConnectionRefusedError: pass
                else:
                    with old.makefile('rb') as reader:
                        if reader.readline(16) != b'released\n':
                            raise OSError('桌面旧手柄未确认释放，请重连桌面中控')
        self.bridge = DesktopInputServer(path, self)
        self.bridge_thread = threading.Thread(target=self.bridge.serve_forever, name='desktop-input-bridge', daemon=True)
        self.bridge_thread.start()

    def close(self):
        if self.bridge:
            self.bridge.shutdown()
            self.bridge.server_close()
            self.bridge_thread.join(2)
            Path(self.bridge.server_address).unlink(missing_ok=True)
        self.store.close()
        self.controller.close()


class DesktopInputServer(socketserver.ThreadingMixIn, socketserver.UnixStreamServer):
    """Trusted local SSH users enter the same arbitration as paired phone sessions."""
    daemon_threads = True

    def __init__(self, path, robot):
        self.robot = robot
        self.peers = set()
        self.peers_lock = threading.Lock()
        # The systemd runtime directory is private to the service and SSH login group.
        super().__init__(str(path), DesktopInputHandler)
        try:
            os.chmod(path, 0o660)
        except BaseException:
            self.server_close()
            raise

    def server_close(self):
        with self.peers_lock:
            for peer in tuple(self.peers):
                try: peer.shutdown(socket.SHUT_RDWR)
                except OSError: pass
        super().server_close()


class DesktopInputHandler(socketserver.StreamRequestHandler):
    def handle(self):
        robot = self.server.robot
        # Desktop browser identifiers are meaningful only inside this SSH connection.
        salt = secrets.token_bytes(16)
        owners = {}
        outgoing = queue.Queue(maxsize=8)

        def stop():
            try: self.request.shutdown(socket.SHUT_RDWR)
            except OSError: pass

        def publish(obj):
            try: outgoing.put_nowait(obj)
            except queue.Full: stop()

        def translate(result):
            result = dict(result)
            if result.get('owner') in owners: result['owner'] = owners[result['owner']]
            return result

        def write():
            try:
                while True:
                    row = outgoing.get()
                    if row is None: break
                    self.wfile.write(json.dumps(row, ensure_ascii=False, allow_nan=False).encode() + b'\n')
            except (OSError, ValueError):
                stop()

        unsub = None
        writer = threading.Thread(target=write, daemon=True)
        writer.start()
        previous = None
        with self.server.peers_lock: self.server.peers.add(self.request)
        try:
            pad = robot.controller.transport.call({'action':'connect'})
            if not pad.get('available'): raise ControlError(pad.get('reason') or '手柄接口未就绪')
            def event(value):
                publish({'event':'status','payload':translate(value)})
            unsub = robot.controller.transport.subscribe_input_status(event)
            while True:
                raw = self.rfile.readline(65537)
                if not raw: break
                if not raw.endswith(b'\n') or len(raw) > 65536: break
                row = json.loads(raw)
                ident, command = row['id'], row['command']
                try:
                    action = command['action']
                    if action == 'reset':
                        # A desktop maintenance handoff retires this desktop's own input.
                        if previous: robot.release(previous)
                        result = robot.controller.transport._local_status()
                    elif action in ('state','close'):
                        client = command.get('owner')
                        if not isinstance(client, str) or not re.fullmatch('[A-Za-z0-9_-]{8,80}', client):
                            raise ValueError('无效网页标识')
                        owner = hashlib.sha256(salt + client.encode()).hexdigest()
                        if action == 'state':
                            owners[owner] = client
                        result = robot.desktop_input(owner, ident, command)
                        if action == 'state' and result.get('accepted'): previous = owner
                        if action == 'close':
                            owners.pop(owner,None)
                            if previous == owner: previous = None
                    else:
                        raise ValueError('不支持的手柄操作')
                    publish({'id':ident,'result':translate(result)})
                except (ControlError, ValueError, OSError) as exc:
                    status = translate(robot.controller.transport._local_status())
                    publish({'id':ident,'result':{**status,'accepted':False,'reason':str(exc)}})
        except (ValueError, TypeError, KeyError, ControlError, OSError) as exc:
            publish({'event':'status','payload':{'available':False,'reason':str(exc)}})
        finally:
            if unsub: unsub()
            if previous: robot.release(previous)
            with self.server.peers_lock: self.server.peers.discard(self.request)
            try: outgoing.put_nowait(None)
            except queue.Full:
                stop()
                try: outgoing.get_nowait()
                except queue.Empty: pass
                outgoing.put_nowait(None)
            writer.join(timeout=.2)
