"""Replace a single device's obsolete user known_hosts entries after an SSH mismatch."""
import base64
from dataclasses import dataclass
import hashlib
import hmac
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import threading

from ssh_connect import normalize_target, SSHConnectError


_ALGORITHMS = {
    'ED25519': ('ssh-ed25519', (b'ssh-ed25519',)),
    'RSA': ('rsa-sha2-512,rsa-sha2-256,ssh-rsa', (b'ssh-rsa',)),
    'ECDSA': ('ecdsa-sha2-nistp256,ecdsa-sha2-nistp384,ecdsa-sha2-nistp521', (b'ecdsa-sha2-nistp256', b'ecdsa-sha2-nistp384', b'ecdsa-sha2-nistp521')),
}
_WRITE_LOCK = threading.Lock()


@dataclass(frozen=True)
class HostChallenge:
    target: str
    host: str
    port: int
    algorithm: str
    fingerprint: str
    path: Path
    file_digest: bytes
    line: int


def challenge_from_error(target, detail):
    """Only accept OpenSSH's specific changed-key diagnostic for the selected host."""
    detail = str(detail)
    failure = re.search(r'Host key for (\S+) has changed and you have requested strict checking', detail, re.I)
    fp = re.search(r'The fingerprint for the (ED25519|ECDSA|RSA) key sent by the remote host is'
                   r'[\s/]*(SHA256:[A-Za-z0-9+/]{43})(?![A-Za-z0-9+/])', detail, re.I)
    entry = re.search(r'Offending \S+ key in ([^\r\n]+?):([1-9]\d*)(?=\s|$|[；;])', detail, re.I)
    if not (failure and fp and entry):
        return None
    target = normalize_target(target)
    host = target.split('@', 1)[1].lower()
    identity = failure[1].lower()
    port = 22
    if identity != host:
        custom = re.fullmatch(r'\[([^\]]+)\]:([0-9]{1,5})', identity)
        if not custom or custom[1] != host or not 0 < int(custom[2]) <= 65535:
            return None
        port = int(custom[2])
    path = Path.home() / '.ssh' / 'known_hosts'
    if Path(entry[1]) not in (path, Path('~/.ssh/known_hosts')):
        return None
    try:
        if path.is_symlink():
            return None
        digest = hashlib.sha256(path.read_bytes()).digest()
    except OSError:
        return None
    return HostChallenge(target, host, port, fp[1].upper(), fp[2], path, digest, int(entry[2]))


def _scan_key(challenge):
    algorithms, formats = _ALGORITHMS[challenge.algorithm]
    # Use the same OpenSSH client as the working transport. Some Windows builds
    # cannot negotiate a modern ZERO host key using their bundled ssh-keyscan.
    with tempfile.TemporaryDirectory(prefix='microduck-hostkey-') as directory:
        records = Path(directory) / 'probe_known_hosts'
        options = [
            'IgnoreUnknown=KnownHostsCommand', 'BatchMode=yes', 'PreferredAuthentications=none', 'PubkeyAuthentication=no',
            'PasswordAuthentication=no', 'KbdInteractiveAuthentication=no', 'HostbasedAuthentication=no',
            'ControlMaster=no', 'ControlPath=none', 'ClearAllForwardings=yes', 'ForwardAgent=no',
            'PermitLocalCommand=no', 'ConnectTimeout=5', 'ConnectionAttempts=1',
            'GlobalKnownHostsFile=none', 'KnownHostsCommand=none', 'VerifyHostKeyDNS=no',
            'UpdateHostKeys=no', 'HashKnownHosts=no', 'StrictHostKeyChecking=accept-new',
            'UserKnownHostsFile=' + records.name, 'HostKeyAlgorithms=' + algorithms,
        ]
        args = ['ssh', '-T', '-N', *(v for option in options for v in ('-o', option)),
                '-p', str(challenge.port), challenge.target]
        try:
            subprocess.run(args, cwd=directory, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                           stderr=subprocess.DEVNULL, timeout=8,
                           creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
        except subprocess.TimeoutExpired:
            # A server allowing authentication method "none" can keep -N open.
            if not records.is_file():
                raise
        lines = records.read_bytes().splitlines() if records.is_file() else []
    for line in lines:
        parts = line.split()
        if len(parts) != 3 or parts[1] not in formats:
            continue
        try:
            wire = base64.b64decode(parts[2], validate=True)
        except ValueError:
            continue
        key_type = parts[1]
        if not wire.startswith(len(key_type).to_bytes(4, 'big') + key_type):
            continue
        fp = base64.b64encode(hashlib.sha256(wire).digest()).rstrip(b'=').decode('ascii')
        if hmac.compare_digest('SHA256:' + fp, challenge.fingerprint):
            return key_type + b' ' + parts[2]
    raise SSHConnectError('未读到与此次 SSH 连接一致的设备指纹，已保留原记录。')


def _matches(token, host):
    if token.startswith(b'|1|'):
        try:
            _, _, salt, hashed = token.split(b'|')
            mac = hmac.digest(base64.b64decode(salt, validate=True), host, 'sha1')
            return hmac.compare_digest(mac, base64.b64decode(hashed, validate=True))
        except ValueError:
            return False
    pattern = re.escape(token.lower()).replace(br'\*', b'.*').replace(br'\?', b'.')
    return bool(re.fullmatch(pattern, host))


def _updated_file(challenge, previous, key):
    identity = (challenge.host if challenge.port == 22 else
                f'[{challenge.host}]:{challenge.port}').encode('ascii')
    result = []
    label = None
    for i, line in enumerate(previous.splitlines(keepends=True), 1):
        fields = re.match(rb'^([ \t]*)([^#@ \t\r\n]+)([ \t]+[^\r\n]+)', line)
        if not fields:
            result.append(line)
            continue
        aliases = fields[2].split(b',')
        excluded = any(a.startswith(b'!') and _matches(a[1:], identity) for a in aliases)
        matched = [] if excluded else [a for a in aliases if _matches(a, identity)]
        if not matched:
            result.append(line)
            continue
        if any(b'*' in a or b'?' in a for a in matched):
            raise SSHConnectError('此地址使用共享 SSH 通配规则，已保留原记录。')
        if i == challenge.line:
            label = matched[0]
        remaining = [a for a in aliases if a not in matched]
        if remaining:
            result.append(fields[1] + b','.join(remaining) + line[fields.end(2):])
    if label is None:
        raise SSHConnectError('旧记录与此次 SSH 报错不一致，已保留原记录。')
    eol = b'\r\n' if b'\r\n' in previous else b'\n'
    if result and not result[-1].endswith(b'\n'):
        result.append(eol)
    result.append(label + b' ' + key + eol)
    return b''.join(result)


def trust_challenge(challenge, cancelled=None):
    """Pin the exact reported key before reconnecting. Never leave an unpinned gap."""
    def check_cancelled():
        if cancelled is not None and cancelled():
            raise SSHConnectError('SSH 连接已切换，此次记录更新已取消。')

    path = challenge.path
    try:
        check_cancelled()
        key = _scan_key(challenge)
        with _WRITE_LOCK:
            check_cancelled()
            previous = path.read_bytes()
            if path.is_symlink() or hashlib.sha256(previous).digest() != challenge.file_digest:
                raise SSHConnectError('本机 SSH 记录已变动，请重新连接。')
            updated = _updated_file(challenge, previous, key)
            fd, temporary = tempfile.mkstemp(dir=path.parent, prefix='.known-hosts-')
            name = Path(temporary)
            try:
                with os.fdopen(fd, 'wb') as stream:
                    stream.write(updated)
                    stream.flush()
                    os.fsync(stream.fileno())
                shutil.copystat(path, name)
                if path.is_symlink() or path.read_bytes() != previous:
                    raise SSHConnectError('本机 SSH 记录已变动，请重新连接。')
                check_cancelled()
                if os.name == 'nt':
                    # Unlike renaming the temporary file, ReplaceFile keeps the original ACL.
                    import ctypes
                    from ctypes import wintypes
                    replace = ctypes.WinDLL('kernel32', use_last_error=True).ReplaceFileW
                    replace.argtypes = (wintypes.LPCWSTR, wintypes.LPCWSTR, wintypes.LPCWSTR,
                                        wintypes.DWORD, wintypes.LPVOID, wintypes.LPVOID)
                    replace.restype = wintypes.BOOL
                    if not replace(str(path), str(name), None, 0, None, None):
                        raise ctypes.WinError(ctypes.get_last_error())
                else:
                    os.replace(name, path)
            finally:
                name.unlink(missing_ok=True)
    except subprocess.TimeoutExpired:
        raise SSHConnectError('读取 ZERO 的 SSH 公钥超时，已保留原记录。') from None
    except OSError as exc:
        raise SSHConnectError('无法更新本机 SSH 记录：' + str(exc)) from None
