"""Deploy the Zero web application over the connected desktop management channel."""
import base64
import hashlib
import io
import ipaddress
import re
import zipfile
from pathlib import Path

from controls import ControlError

ROOT = Path(__file__).resolve().parent
MAX_PACKAGE = 12 * 1024 * 1024
# Staging runs as the SSH user, with no sudo password or device key in its input.
STAGE = """
import base64,json,os,sys,tempfile
data=base64.b64decode(sys.stdin.buffer.read(),validate=True)
fd,path=tempfile.mkstemp(prefix='microduck-mobile-',suffix='.zip',dir='/tmp')
try:
    with os.fdopen(fd,'wb') as out: out.write(data)
    connection = os.environ.get('SSH_CONNECTION', '').split()
    print(json.dumps({'path':path, 'server_ip':connection[2] if len(connection) == 4 else ''}))
except BaseException:
    os.unlink(path)
    raise
"""


def build_package(root=ROOT):
    required = ['zero_web.py', 'zero_robot.py', 'mobile_ble.py', 'mobile_btd_name.py', 'zero_identity.py', 'management-profile.json',
                'DEPLOYMENT-IDENTITY.json',
                'static/mobile/index.html', 'static/mobile/app.js', 'static/mobile/ai.js',
                'static/mobile/ai.css', 'static/mobile/mobile.css', 'static/camera.js', 'static/ai-panel.js',
                'static/control-session.js', 'static/audio-level.js', 'static/messages.js']
    files = {root / name for name in required}
    files.add(root / 'mobile_discovery.py')
    files.update(root / 'resources/mobile-network' / name for name in
                 ('microduck-mobile-discovery.service', 'microduck-mobile-ble.service',
                  'dbus_next-0.2.3-py3-none-any.whl', '91-microduck-mobile'))
    files.update(root.glob('ai_*.py'))
    modules = (
        'zero_ai_host board_audio connection_retry control_socket controls input_channel '
        'install_handoff maintenance_worker management_profile manual_robotd_stop power_control '
        'process_lifecycle raw_telemetry release_identity remote_audio remote_input service_channel '
        'service_data service_rpc session_sequences socket_transport ssh_connect startup_gate sudo_credential '
        'telemetry voice_preferences wifi_manager workspace_policy'
    )
    files.update(root / (name + '.py') for name in modules.split())
    files.update(path for path in (root / 'static/mobile').rglob('*') if path.is_file())
    files.update((root / '_ai_vendor').rglob('*.py'))
    for name in ('_ai_vendor/SOURCE.json', 'THIRD_PARTY_NOTICES.md', 'LICENSE-SCOPE.txt'):
        files.add(root / name)
    files.update(path for path in (root / 'licenses').rglob('*') if path.is_file())
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, 'w') as archive:
        for path in sorted(files):
            if not path.is_file():
                raise ControlError('手机中控包缺少 ' + path.relative_to(root).as_posix(), 503)
            # Fixed metadata makes the application ID stable across Windows extraction dates.
            member = zipfile.ZipInfo(path.relative_to(root).as_posix())
            member.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(member, path.read_bytes())
    data = buffer.getvalue()
    if len(data) > MAX_PACKAGE:
        raise ControlError('手机中控包超过安装大小上限', 400)
    return data


def _helper():
    return (ROOT / 'mobile_deploy.py').read_text(encoding='utf-8')


class MobileInstaller:
    """Internal credential lookup for the desktop SSH forward."""
    def __init__(self, connection, service_controller):
        self.connection = connection
        self.service = service_controller

    def info(self):
        if not self.connection or not self.service:
            raise ControlError('请先通过 SSH 连接 Zero。', 409)
        with self.connection.operation_lock:
            connection = self.connection.status()
            transport = self.service.transport
            if not connection.get('connected') or not transport.target or transport.target != connection.get('target'):
                raise ControlError('请先通过 SSH 连接这台 Zero。', 409)
            data = transport._manage(['python3', '-c', _helper(), 'info'], record_output=False)
            return {**data, 'target': transport.target}


def firmware_is_current(transport, snapshot):
    """Use fresh native feedback first. When absent compare the installed binary once."""
    import json
    from release_identity import BUILD
    report = (snapshot.get('bus') or {}).get('build')
    if snapshot.get('service_sample_fresh') and isinstance(report, str) and report:
        return report == BUILD
    identity = json.loads((ROOT / 'DEPLOYMENT-IDENTITY.json').read_text(encoding='utf-8'))
    expected = identity['after_sha256']
    if not re.fullmatch('[0-9a-f]{64}', expected):
        raise ControlError('中控缺少随包固件的二进制指纹。', 409)
    check = """import hashlib,json,pathlib,subprocess
path=pathlib.Path('/opt/robot/feetech-ft5-r5/robotd')
unit=subprocess.run(['systemctl','show','robotd.service','--property=ExecStart','--value'],
                    capture_output=True,text=True,timeout=8)
if path.is_file() and unit.returncode==0 and ('path='+str(path)+' ') in unit.stdout:
    digest=hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1048576), b''):
            digest.update(chunk)
    value=digest.hexdigest()
else:
    value=''
print(json.dumps({'sha256':value}))"""
    result = transport._manage(['python3', '-c', check], privileged=False, record_output=False)
    return result.get('sha256') == expected


def update_application(transport, password=None, progress=None):
    if transport.target:
        login = transport.target.split('@', 1)[0]
    else:
        import sys
        if not sys.platform.startswith('linux'):
            raise ControlError('请先通过 SSH 连接 Zero，再执行系统维护升级。', 409)
        import os
        import pwd
        login = pwd.getpwuid(os.getuid()).pw_name
    def note(status, detail):
        event = {'step': '设备应用', 'status': status, 'detail': detail}
        if progress:
            progress(event)
        if transport.log:
            transport.log.add('系统维护 / 设备应用', status + ' · ' + detail)
    stage = None
    note('开始', '正在上传鸭鸭中控应用')
    try:
        data = build_package()
        receipt = transport._manage(['python3', '-c', STAGE], privileged=False,
                                    input_data=base64.b64encode(data).decode('ascii'), record_output=False)
        path = receipt.get('path', '')
        if not re.fullmatch(r'/tmp/microduck-mobile-[a-z0-9_]{8}\.zip', path):
            raise ControlError('Zero 未返回有效的应用暂存路径。', 503)
        stage = path
        note('开始', '正在启用 Zero 上的鸭鸭中控')
        result = transport._manage(['python3', '-c', _helper(), 'install', stage,
                                    hashlib.sha256(data).hexdigest(), login],
                                   password=password, record_output=False, raw_output_handler=lambda _: None, timeout=260)
        if result.get('running') is not True:
            raise ControlError('设备应用未返回就绪回执。', 503)
        url = ''
        for value in (result.get('ip'), receipt.get('server_ip')):
            try:
                addr = ipaddress.IPv4Address(value)
            except ipaddress.AddressValueError:
                continue
            if not (addr.is_unspecified or addr.is_loopback or addr.is_multicast):
                url = f'http://{addr}:8091/'
                break
        message = '手机中控地址 ' + url if url else '手机中控已就绪，暂未读到局域网 IP'
        note('成功', message)
        return {'running': True, 'version': result.get('version', ''),
                'updated': result.get('updated') is True, 'url': url, 'message': message}
    except Exception as exc:
        note('失败', str(exc))
        raise
    finally:
        if stage:
            try:
                transport._manage(['python3', '-c',
                                   "import sys,pathlib;pathlib.Path(sys.argv[1]).unlink(missing_ok=True);print('{}')",
                                   stage], privileged=False, record_output=False)
            except Exception:
                pass
