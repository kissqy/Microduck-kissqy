"""One-shot, SSH-authorized installer. Deploy the app and its local-network integration."""
import fcntl
import grp
import hashlib
import http.client
import io
import json
import os
from pathlib import Path, PurePosixPath
import pwd
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import time
import zipfile

ROOT = Path('/opt/microduck-mobile')
STATE = Path('/var/lib/microduck-mobile')
UNIT = Path('/etc/systemd/system/microduck-mobile.service')
NAME = UNIT.name
PORT = 8091
MAX_PACKAGE = 12 * 1024 * 1024


def systemctl(*args, check=True):
    proc = subprocess.run(['systemctl', *args], capture_output=True, text=True, timeout=25)
    if check and proc.returncode:
        raise RuntimeError(proc.stderr.strip()[-500:] or ('systemctl ' + args[0] + ' 失败'))
    return proc.stdout.strip()


def health():
    client = http.client.HTTPConnection('127.0.0.1', PORT, timeout=1)
    try:
        client.request('GET', '/api/mobile/health')
        response = client.getresponse()
        body = json.loads(response.read(4096))
        if (response.status == 200 and isinstance(body, dict) and body.get('ready') is True
                and body.get('version')):
            return str(body['version'])
    except (OSError, ValueError, http.client.HTTPException):
        pass
    finally:
        client.close()
    return ''


def info():
    installed = UNIT.is_file() and (ROOT / 'current/zero_web.py').is_file()
    active = installed and systemctl('is-active', NAME, check=False) == 'active'
    version = health() if active else ''
    keypath = STATE / 'access.key'
    key = keypath.read_text(encoding='ascii').strip() if installed and keypath.is_file() else ''
    return {'installed': installed, 'running': bool(version), 'version': version, 'port': PORT, 'key': key}


def unit_for(group):
    if not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_.-]*\$?|[0-9]+', group):
        raise ValueError('Zero SSH 用户组无效')
    return f"""[Unit]
Description=Microduck mobile console
After=network.target

[Service]
Type=simple
User=root
Group={group}
WorkingDirectory=/opt/microduck-mobile/current
ExecStart=/usr/bin/python3 -B /opt/microduck-mobile/current/zero_web.py
ExecStartPost=-+/usr/bin/systemctl --no-block start microduck-mobile-discovery.service microduck-mobile-ble.service
Environment=HOME=/var/lib/microduck-mobile
Environment=MICRODUCK_MOBILE_STATE=/var/lib/microduck-mobile
Environment=MICRODUCK_MOBILE_STATE_DIR=/var/lib/microduck-mobile
Environment=MICRODUCK_MOBILE_KEY_FILE=/var/lib/microduck-mobile/access.key
StateDirectory=microduck-mobile
StateDirectoryMode=0700
RuntimeDirectory=microduck-mobile
RuntimeDirectoryMode=0750
Restart=on-failure
RestartSec=3
TimeoutStopSec=8
KillMode=control-group
NoNewPrivileges=true
PrivateTmp=true
ProtectHome=true
ProtectSystem=full
ReadOnlyPaths=/opt/microduck-mobile
ReadWritePaths=-/etc/robot

[Install]
WantedBy=multi-user.target
"""


def write_atomically(path, data, mode):
    fd, tmp = tempfile.mkstemp(prefix='.mobile-', dir=path.parent)
    try:
        with os.fdopen(fd, 'wb') as stream:
            stream.write(data)
            stream.flush()
            os.fsync(stream.fileno())
            os.fchmod(stream.fileno(), mode)
        os.replace(tmp, path)
    finally:
        Path(tmp).unlink(missing_ok=True)


def change_current(release, root=None):
    root = ROOT if root is None else root
    current = root / 'current'
    temporary = root / '.current-new'
    temporary.unlink(missing_ok=True)
    if release is None:
        current.unlink(missing_ok=True)
        return
    temporary.symlink_to(release)
    os.replace(temporary, current)


def install_release(data, release):
    if release.exists():
        return
    scratch = Path(tempfile.mkdtemp(prefix='.new-', dir=release.parent))
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            if sum(item.file_size for item in archive.infolist()) > 48 * 1024 * 1024:
                raise ValueError('解包大小超限')
            for item in archive.infolist():
                name = PurePosixPath(item.filename)
                if (name.is_absolute() or '..' in name.parts or '\\' in item.filename
                        or not name.parts or item.is_dir()):
                    raise ValueError('手机中控包文件路径无效')
                dest = scratch.joinpath(*name.parts)
                dest.parent.mkdir(parents=True, exist_ok=True)
                with archive.open(item) as source, dest.open('xb') as output:
                    shutil.copyfileobj(source, output)
        if not (scratch / 'zero_web.py').is_file() or not (scratch / 'static/mobile/index.html').is_file():
            raise ValueError('安装包缺少手机中控入口')
        scratch.chmod(0o755)
        scratch.rename(release)
    finally:
        if scratch.exists():
            shutil.rmtree(scratch)


def hook_files(prefix, release):
    network = release / 'resources/mobile-network'
    dispatcher = prefix / 'etc/NetworkManager/dispatcher.d'
    hook = '91-microduck-mobile'
    system_units = prefix / 'etc/systemd/system'
    return {
        system_units / 'microduck-mobile-discovery.service': ((network / 'microduck-mobile-discovery.service').read_bytes(), 0o644),
        system_units / 'microduck-mobile-ble.service': ((network / 'microduck-mobile-ble.service').read_bytes(), 0o644),
        dispatcher / 'no-wait.d' / hook: ((network / hook).read_bytes(), 0o755),
        dispatcher / hook: ('no-wait.d/' + hook, None),
    }


def previous_file(path):
    if path.is_symlink():
        return os.readlink(path), None
    if path.exists():
        return path.read_bytes(), stat.S_IMODE(path.stat().st_mode)
    return None


def put_file(path, record):
    if record is None:
        path.unlink(missing_ok=True)
        return
    value, mode = record
    path.parent.mkdir(parents=True, exist_ok=True)
    if mode is None:
        path.unlink(missing_ok=True)
        path.symlink_to(value)
    else:
        write_atomically(path, value, mode)


def restore_before_failure(previous, old_unit, enabled, active):
    systemctl('stop', NAME, check=False)
    if not enabled:
        systemctl('disable', NAME, check=False)
    change_current(previous)
    if old_unit is None:
        UNIT.unlink(missing_ok=True)
    else:
        write_atomically(UNIT, old_unit, 0o644)
    systemctl('daemon-reload')
    if enabled:
        systemctl('enable', NAME)
    if active:
        systemctl('start', NAME)


def install(path, digest, login, *, prefix=Path('/')):
    if not re.fullmatch('/tmp/microduck-mobile-[a-z0-9_]{8}\\.zip', path) or not re.fullmatch('[0-9a-f]{64}', digest):
        raise ValueError('安装来源无效')
    with os.fdopen(os.open(path, os.O_NOFOLLOW | os.O_RDONLY | os.O_NONBLOCK), 'rb') as stream:
        identity = os.fstat(stream.fileno())
        if not stat.S_ISREG(identity.st_mode) or not 0 < identity.st_size <= MAX_PACKAGE:
            raise ValueError('手机中控安装包大小无效')
        data = stream.read(MAX_PACKAGE + 1)
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError('SSH 上传后的手机中控包不完整')
    STATE.mkdir(parents=True, mode=0o700, exist_ok=True)
    with (STATE / 'install.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        ROOT.mkdir(parents=True, mode=0o755, exist_ok=True)
        release = ROOT / ('release-' + digest[:20])
        install_release(data, release)
        current = ROOT / 'current'
        previous = os.readlink(current) if current.is_symlink() else None
        old_unit = UNIT.read_bytes() if UNIT.is_file() else None
        previous_group = re.search(rb'^Group=([A-Za-z0-9_.-]+)$', old_unit or b'', re.M)
        if previous_group:
            group = previous_group[1].decode('ascii')
        else:
            # A root SSH upgrade still serves the normal R4 desktop login.
            if login == 'root':
                try:
                    pwd.getpwnam('radxa')
                    login = 'radxa'
                except KeyError:
                    pass
            group = grp.getgrgid(pwd.getpwnam(login).pw_gid).gr_name
        desired_unit = unit_for(group).encode('utf-8')
        enabled = systemctl('is-enabled', NAME, check=False) == 'enabled'
        active = systemctl('is-active', NAME, check=False) == 'active'
        desired_hooks = hook_files(prefix, release)
        previous_hooks = {p: previous_file(p) for p in desired_hooks}
        changed_hooks = [p for p in desired_hooks if desired_hooks[p] != previous_hooks[p]]
        serving = False
        if active and previous == release.name and old_unit == desired_unit and not changed_hooks:
            try:
                pid = systemctl('show', NAME, '-p', 'MainPID', '--value')
                serving = pid.isdigit() and (Path('/proc') / pid / 'cwd').samefile(release) and bool(health())
            except OSError:
                pass
        try:
            for hook in changed_hooks:
                put_file(hook, desired_hooks[hook])
            if old_unit != desired_unit:
                write_atomically(UNIT, desired_unit, 0o644)
            if old_unit != desired_unit or changed_hooks:
                systemctl('daemon-reload')
            if previous != release.name:
                change_current(release.name)
            if not enabled:
                systemctl('enable', NAME)
            if not serving:
                systemctl('restart', NAME)
                deadline = time.monotonic() + 12
                while not health():
                    if time.monotonic() >= deadline:
                        raise RuntimeError('手机中控未能在 8091 端口启动，请检查 microduck-mobile.service 的日志。')
                    time.sleep(0.25)
        except Exception as error:
            try:
                for hook in changed_hooks:
                    put_file(hook, previous_hooks[hook])
                restore_before_failure(previous, old_unit, enabled, active)
            except Exception as recovery:
                raise RuntimeError(f'{error}。恢复上一版时失败：{recovery}') from error
            raise
        (STATE / 'discovery-speech.json').unlink(missing_ok=True)
        for entry in ROOT.glob('release-*'):
            if entry.name not in {previous, release.name} and re.fullmatch('release-[0-9a-f]{20}', entry.name):
                shutil.rmtree(entry)
        # The SSH installer is invoked via python -c outside the app directory.
        sys.path.insert(0, str(release))
        try:
            from mobile_discovery import current_ip
            ip = current_ip()
        except (ImportError, OSError, ValueError, RuntimeError, subprocess.SubprocessError):
            ip = ''
        finally:
            sys.path.pop(0)
        return {'running': True, 'version': health(), 'updated': not serving, 'ip': ip}


def image_group(rootfs, username):
    entry = next((line.split(':') for line in (rootfs / 'etc/passwd').read_text().splitlines()
                  if line.split(':')[0] == username), None)
    if not entry or len(entry) < 4 or not entry[3].isdecimal():
        raise ValueError('R4 根分区中没有 SSH 用户 ' + username)
    gid = entry[3]
    return next((fields[0] for line in (rootfs / 'etc/group').read_text().splitlines()
                 if len(fields := line.split(':')) >= 3 and fields[2] == gid), gid)


def provision(rootfs, package, username='radxa', overlay=None):
    rootfs = Path(rootfs).resolve()
    if rootfs == Path('/') or not (rootfs / 'etc/os-release').exists() and not (rootfs / 'usr/lib/os-release').exists():
        raise ValueError('请指定已挂载的 R4 Linux 根分区目录')
    state = rootfs / STATE.relative_to('/')
    if state.is_symlink() or state.exists() and any(state.iterdir()):
        raise ValueError('这个根分区含设备私有状态，请使用干净的 R4 镜像制作预装包')
    blob = Path(package).read_bytes()
    if not 0 < len(blob) <= MAX_PACKAGE:
        raise ValueError('应用包大小无效')
    group = image_group(rootfs, username)
    output = Path(overlay).resolve() if overlay else rootfs
    if overlay and (output == Path('/') or output == rootfs or output.exists() and any(output.iterdir())):
        raise ValueError('overlay 必须是单独的空目录')
    for directory in (ROOT, UNIT.parent, Path('/etc/NetworkManager/dispatcher.d/no-wait.d')):
        if not (output / directory.relative_to('/')).resolve().is_relative_to(output):
            raise ValueError('镜像路径指向根分区之外：' + str(directory))
    root = output / ROOT.relative_to('/')
    root.mkdir(mode=0o755, parents=True, exist_ok=True)
    release = root / ('release-' + hashlib.sha256(blob).hexdigest()[:20])
    install_release(blob, release)
    for path, record in hook_files(output, release).items():
        put_file(path, record)
    unit = output / UNIT.relative_to('/')
    unit.parent.mkdir(parents=True, exist_ok=True)
    write_atomically(unit, unit_for(group).encode(), 0o644)
    change_current(release.name, root)
    wants = unit.parent / 'multi-user.target.wants'
    wants.mkdir(parents=True, exist_ok=True)
    link = wants / NAME
    target = '../' + NAME
    if link.is_symlink() and os.readlink(link) != target:
        # Normalize an offline systemctl enable link without following it onto the build host.
        link.unlink()
    if not link.is_symlink():
        link.symlink_to(target)
    return {'preinstalled': True, 'service': NAME, 'package_sha256': hashlib.sha256(blob).hexdigest()}


if __name__ == '__main__':
    try:
        if sys.argv[1:] == ['info']:
            result = info()
        elif sys.argv[1:2] == ['provision']:
            import argparse
            parser = argparse.ArgumentParser(description='把设备应用预装进已挂载的 R4 根分区')
            parser.add_argument('--rootfs', required=True)
            parser.add_argument('--package', required=True)
            parser.add_argument('--user', default='radxa')
            parser.add_argument('--overlay', help='写到空目录，供 ext4/debugfs 导入；根分区只读')
            args = parser.parse_args(sys.argv[2:])
            result = provision(args.rootfs, args.package, args.user, args.overlay)
        elif len(sys.argv) == 5 and sys.argv[1] == 'install':
            result = install(*sys.argv[2:])
        else:
            raise ValueError('未知安装操作')
        print(json.dumps(result, ensure_ascii=False))
    except Exception as exc:
        sys.exit('手机中控操作失败：' + str(exc))
