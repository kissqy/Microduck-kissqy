"""One shared AI session for the ZERO console, backed by the installed V322 worker."""
from collections import deque
from functools import wraps
import json
import os
from pathlib import Path
import select
import signal
import subprocess
import sys
import threading
import time
import uuid

from ai_action_gate import ActionDenied
from ai_input_lease import validate_input_token
from ai_preferences import AIPreferences
from ai_remote import RemoteAI
from ai_runtime import AIHub


class _Trace:
    """Recent downloadable JSONL. Ordinary conversation never writes to the SD card."""
    name = 'AI-Dialogue-ZERO.jsonl'
    capacity = 4 * 1024 * 1024

    def __init__(self):
        self.lines = deque()
        self.size = 0
        self.lock = threading.Lock()
        self.trimmed = False

    def append(self, line):
        data = line.encode('utf-8')
        with self.lock:
            self.lines.append(data)
            self.size += len(data)
            while self.size > self.capacity:
                self.size -= len(self.lines.popleft())
                self.trimmed = True

    def read_bytes(self):
        with self.lock:
            prefix = b'{"kind":"trace_history_trimmed"}\n' if self.trimmed else b''
            return prefix + b''.join(self.lines)


class _LocalCamera:
    @staticmethod
    def prepare_ai_camera():
        from ai_camera_setup import prepare
        return prepare()

    @staticmethod
    def restore_ai_camera(snapshot):
        from ai_camera_setup import restore
        return restore(snapshot)


class _InstalledVoice(RemoteAI):
    """Use the original worker protocol over two local pipes, without an SSH relay."""

    def __init__(self, hub):
        super().__init__(hub, None, hub.stop_event)
        self.process = None
        self.pipe_lock = threading.RLock()

    def _send_locked(self, message):
        proc = self.process
        if proc is None or proc.poll() is not None:
            raise ActionDenied('ZERO 语音进程已退出或尚未启动')
        packet = memoryview((json.dumps(message, ensure_ascii=False) + '\n').encode())
        fd = proc.stdin.fileno()
        deadline = time.monotonic() + 4
        while packet:
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not select.select([], [fd], [], remaining)[1]:
                # A partial JSON line cannot be replayed safely on this pipe.
                self.stop_event.set()
                self._terminate(proc)
                raise TimeoutError('ZERO 语音进程未接收操作')
            try:
                count = os.write(fd, packet)
            except BlockingIOError:
                continue
            packet = packet[count:]

    def _control(self, message):
        with self.pipe_lock:
            self._send_locked(message)

    @staticmethod
    def _terminate(proc):
        for sig in (signal.SIGTERM, signal.SIGKILL):
            if proc.poll() is not None:
                return
            try:
                os.killpg(proc.pid, sig)
            except ProcessLookupError:
                return
            try:
                proc.wait(timeout=.7)
                return
            except subprocess.TimeoutExpired:
                continue

    def close(self):
        self.close_mouth()
        self.stop_event.set()
        with self.pipe_lock:
            proc = self.process
            if proc is None or proc.poll() is not None:
                return
            try:
                self._send_locked({'action': 'stop'})
                proc.wait(timeout=.6)
            except (OSError, ValueError, ActionDenied, subprocess.TimeoutExpired):
                self._terminate(proc)

    def run(self):
        errors = deque(maxlen=8)
        with self.pipe_lock:
            if self.stop_event.is_set():
                return
            worker = Path(__file__).with_name('ai_zero.py')
            proc = subprocess.Popen([sys.executable, '-u', str(worker)], stdin=subprocess.PIPE,
                                    stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                    start_new_session=True)
            self.process = proc
            os.set_blocking(proc.stdin.fileno(), False)

        def drain_errors():
            for line in proc.stderr:
                errors.append(line.decode(errors='replace').strip()[:500])

        diagnostics = threading.Thread(target=drain_errors, name='Microduck-Voice-Stderr', daemon=True)
        diagnostics.start()
        try:
            with self.pipe_lock:
                if self.stop_event.is_set():
                    return
                self._send_locked(self.session_config())
            self._event({'kind': 'worker_started', 'message': 'ZERO 已启动本机语音进程'})
            while True:
                line = proc.stdout.readline(65537)
                if not line:
                    break
                if len(line) > 65536:
                    raise ValueError('ZERO 语音事件超过原协议长度')
                self._event(json.loads(line))
            code = proc.wait(timeout=2)
            diagnostics.join(timeout=.5)
            if code and not self.stop_event.is_set():
                raise RuntimeError('ZERO 语音进程退出 (%d)：%s' % (code, ' '.join(errors)))
        finally:
            self.close_mouth()
            with self.pipe_lock:
                self._terminate(proc)
                self.process = None
                proc.stdin.close()
            proc.stdout.close()
            diagnostics.join(timeout=1)
            proc.stderr.close()
            self.done.set()


def _shared_mutation(method):
    @wraps(method)
    def perform(self, *args, **kwargs):
        with self.mutation_lock:
            nested = self.mutating
            self.mutating = True
            try:
                result = method(self, *args, **kwargs)
                if not nested:
                    self._shared_status(method.__name__)
                return result
            finally:
                self.mutating = nested
    return perform


class ZeroAIHost(AIHub):
    """HTTP callers share config, worker, action gate, events and one robot runtime."""

    def __init__(self, runtime, state_dir=None):
        self.runtime = runtime
        self.last_head_rad = 2.5
        self.catalog_socket_absent = False
        self.instance_id = uuid.uuid4().hex
        self.mutation_lock = threading.RLock()
        self.mutating = False
        state = Path(state_dir or os.environ.get('MICRODUCK_MOBILE_STATE', '/var/lib/microduck-mobile'))
        private = state / 'ai'
        private.mkdir(mode=0o700, parents=True, exist_ok=True)
        private.chmod(0o700)
        super().__init__(runtime.store, runtime.controller,
                         preferences=AIPreferences(private / 'ai-voice.json'))

    def _open_trace(self):
        return _Trace()

    def _write_trace(self, line):
        self.trace_file.append(line)

    def _connected(self):
        # This host lives on ZERO. Individual robotd failures come from its real IPC.
        return True

    def _camera_transport(self):
        return _LocalCamera()

    def _make_provider(self):
        return _InstalledVoice(self)

    def rpc(self, method, params=None):
        self.gate.ensure_input_current()
        if method not in self.ALLOWED_IPC:
            raise ActionDenied('不支持的 AI 固件命令：' + str(method))
        if self.stop_event.is_set() and method not in ('robot.skills', 'robot.policies'):
            raise ActionDenied('AI 已停止，本次动作未发送')
        token = self.gate.input_token()
        if self.gate.catalog_error and method not in ('robot.skills', 'robot.policies'):
            # Allow only the original cleanup of a move/pose this gate already owns.
            cleanup = token and (
                self.gate.active_action == 'walk_short' and method == 'robot.move' and
                params == {'vx': 0, 'vy': 0, 'vyaw': 0} or
                self.gate.active_action == 'body_pose' and method == 'robot.pose' and
                params == {'active': False})
            if not cleanup:
                raise ActionDenied(self.gate.catalog_error)
        if token is not None:
            validate_input_token(token)
        return self.runtime.rpc(method, params or {})

    def robot_state(self, read_policy=True):
        report = super().robot_state(read_policy)
        self.last_head_rad = report['head_rad']
        problem = getattr(self.store, 'problem', '')
        if problem:
            report['fresh'] = False
            report['motion_blockers'] = [problem, *report['motion_blockers']]
        return report

    def _status_head_ranges(self):
        # Reading chat/configuration must not start a telemetry subscription.
        return self.gate.head_ranges(amplitude=self.last_head_rad)

    def _shared_status(self, operation):
        self.log('shared_status', operation=operation, instance_id=self.instance_id,
                 speech_session=self.speech_session)

    def stream(self, after=0):
        with self.cv:
            if after > self.counter:
                after = 0
        yield from super().stream(after)

    def _run(self):
        try:
            super()._run()
        finally:
            self._shared_status('session_closed')

    def status(self):
        with self.cv:
            result = super().status()
            result.update(instance_id=self.instance_id, event_cursor=self.counter, catalog_error=self.gate.catalog_error,
                          running=result['running'] and self.provider is not None and not self.stop_event.is_set())
            return result

    configure = _shared_mutation(AIHub.configure)
    set_audio = _shared_mutation(AIHub.set_audio)
    set_speech = _shared_mutation(AIHub.set_speech)
    set_voices = _shared_mutation(AIHub.set_voices)
    set_voice = _shared_mutation(AIHub.set_voice)
    set_camera_mode = _shared_mutation(AIHub.set_camera_mode)
    inspect_scene = _shared_mutation(AIHub.inspect_scene)
    commit_input = _shared_mutation(AIHub.commit_input)

    def _prepare_start_catalog(self):
        # Voice and HAT do not need a motor daemon to start a conversation.
        try:
            self.load_skills()
        except ActionDenied:
            if not self.gate.catalog_error:
                raise

    @_shared_mutation
    def load_skills(self):
        try:
            skills = self.gate.set_skills(self.rpc('robot.skills', {}))
            if not skills:
                raise ActionDenied('robot.skills 返回了空动作清单')
        except Exception as exc:
            self.catalog_socket_absent = isinstance(exc, (FileNotFoundError, ConnectionRefusedError))
            self.gate.catalog_error = '读取 robot.skills 失败：' + (str(exc) or type(exc).__name__)
            self.gate.set_skills({'skills': [], 'built_in': []})
            self.log('catalog_error', message=self.gate.catalog_error)
            if self.provider and self.provider_ready:
                self.provider.close_mouth()
                self.provider.update_tools(self.gate.tool_definitions())
            raise ActionDenied(self.gate.catalog_error) from exc
        self.catalog_socket_absent = False
        self.gate.catalog_error = ''
        if self.provider and self.provider_ready:
            self.provider.update_tools(self.gate.tool_definitions())
        return skills

    def wait_capture_model(self):
        try:
            return self.gate.wait_capture_model()
        except ActionDenied:
            if self.stop_event.is_set() or not (self.catalog_socket_absent or getattr(self.store, 'problem', '')):
                raise
            # Only a failed motion-state read at capture time enters this branch.
            # A previous catalog error alone is not proof that the robot is still off.
            try:
                self.runtime.rpc('robot.policies', {})
            except (FileNotFoundError, ConnectionRefusedError):
                from maintenance_worker import robotd_state
                if robotd_state().get('robotd_running') is False:
                    return {'accepted': True, 'status': 'no_motion_service',
                            'source': 'local_ipc_absent_robotd_stopped'}
            raise

    @_shared_mutation
    def start(self):
        if self.worker and self.worker.is_alive() and not self.stop_event.is_set():
            return self.status()
        # Only when the existing bench socket is present. A stale path does
        # not prevent a working robotd from serving operations.
        if Path('/run/microduck-maintenance.sock').is_socket():
            from maintenance_worker import send_request
            try:
                bench = send_request({'action': 'status'}, timeout=.6)
            except (FileNotFoundError, ConnectionRefusedError):
                bench = {}
            if bench.get('active'):
                raise ActionDenied('正在编号或硬件测试，退出维护后可启动 AI')
        return super().start()

    @_shared_mutation
    def stop(self):
        result = super().stop()
        notify = getattr(self.store, 'notify_waiters', None)
        if notify:
            notify()
        return result
