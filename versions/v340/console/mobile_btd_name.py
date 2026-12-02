"""Pass the Wi-Fi display name to the stock btd that owns the BLE advertisements."""
from functools import lru_cache
from ipaddress import IPv4Address
import os
from pathlib import Path
import re
import subprocess
import tempfile

UNIT = 'btd.service'
BINARY = '/opt/robot/daemon/current/bin/btd'
DROP_IN = Path('/run/systemd/system') / (UNIT + '.d') / '80-kissqyduck-mobile-name.conf'
HEADER = '# Runtime Bluetooth display name managed by kissqyduck mobile.\n'
NAME_PREFIX = 'kissqy'
# V338 and V339 may leave a running btd with the previous prefix on upgrade.
MANAGED_NAME_PATTERN = rf'(?:duck|{NAME_PREFIX}) [0-9.]+'


def _run(*args):
    try:
        proc = subprocess.run(args, capture_output=True, text=True, timeout=25)
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise RuntimeError(f'{args[0]}: {exc}') from exc
    if proc.returncode and not (args[:2] == ('systemctl', 'show') and
                                'LoadState=not-found' in proc.stdout.splitlines()):
        raise RuntimeError(proc.stderr.strip() or f'{args[0]} exited with {proc.returncode}')
    return proc.stdout


@lru_cache(maxsize=1)
def _supports_name(binary):
    try:
        options = _run(binary, '--help')
    except RuntimeError as exc:
        if isinstance(exc.__cause__, FileNotFoundError):
            return False
        raise
    return bool(re.search(r'(?:^|\s)--name(?:[ =]|$)', options, re.MULTILINE))


@lru_cache(maxsize=8)
def _unavailable(reason):
    print('Bluetooth IP name: ' + reason, flush=True)
    return False


def _unit_state():
    output = _run('systemctl', 'show', UNIT, '-p', 'LoadState', '-p', 'ActiveState',
                  '-p', 'MainPID', '-p', 'ExecStart', '--no-pager')
    return dict(line.split('=', 1) for line in output.splitlines() if '=' in line)


def _running_argv(pid):
    if not pid or pid == '0':
        return None
    try:
        raw = (Path('/proc') / pid / 'cmdline').read_bytes()
    except (FileNotFoundError, ProcessLookupError):
        return None
    return [os.fsdecode(arg) for arg in raw.rstrip(b'\0').split(b'\0')]


def _stopping():
    state = _unit_state().get('ActiveState')
    if state in ('inactive', 'deactivating'):
        return True
    if state in ('active', 'activating'):
        jobs = _run('systemctl', 'list-jobs', UNIT, '--no-legend', '--no-pager', '--plain')
        return any(line.split()[1:3] == [UNIT, 'stop'] for line in jobs.splitlines())
    return False


def _named_dropin(name):
    return HEADER + f'[Service]\nExecStart=\nExecStart={BINARY} --name "{name}"\n'


def _replace(contents):
    if contents is None:
        DROP_IN.unlink(missing_ok=True)
        return
    DROP_IN.parent.mkdir(mode=0o755, parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(mode='w', encoding='utf-8', dir=DROP_IN.parent,
                                     delete=False) as out:
        tmp = Path(out.name)
        try:
            out.write(contents)
            out.flush()
            os.fchmod(out.fileno(), 0o644)
            os.replace(tmp, DROP_IN)
        finally:
            tmp.unlink(missing_ok=True)


def sync_btd_name(name):
    """Apply on Wi-Fi changes. Return True if official btd owns the resulting name."""
    try:
        previous = DROP_IN.read_text(encoding='utf-8')
    except FileNotFoundError:
        previous = None
    if name is None and previous is None:
        return False
    if previous is not None and not previous.startswith(HEADER):
        return _unavailable(f'{DROP_IN} already belongs to another configuration')

    state = _unit_state()
    if state.get('LoadState') != 'loaded':
        return _unavailable(UNIT + ' is ' + state.get('LoadState', 'unavailable'))
    # Match only the unmodified vendor command or our own previous runtime override.
    # Preserve custom arguments (including pairing policy) by leaving other units alone.
    command = re.fullmatch(r'\{ path=' + re.escape(BINARY) +
                           r' ; argv\[\]=(.*?) ; ignore_errors=no ; [^{}]*\}', state.get('ExecStart', ''))
    configured = command.group(1) if command else None
    if configured != BINARY and not (previous is not None and configured and
                                     re.fullmatch(re.escape(BINARY) + ' --name ' + MANAGED_NAME_PATTERN, configured)):
        return _unavailable(UNIT + ' has a custom ExecStart')

    expected = [BINARY]
    desired = HEADER
    if name is not None:
        prefix, _, ip = name.partition(' ')
        if prefix != NAME_PREFIX or str(IPv4Address(ip)) != ip:
            raise ValueError(f'invalid Bluetooth IP name: {name!r}')
        if not _supports_name(BINARY):
            if previous is not None:
                sync_btd_name(None)
            return _unavailable(BINARY + ' does not support --name')
        expected.extend(['--name', name])
        desired = _named_dropin(name)

    changed = previous != desired
    running = state.get('ActiveState') in ('active', 'activating')
    old_argv = _running_argv(state.get('MainPID')) if running else None
    restart_attempted = False
    try:
        if changed:
            _replace(desired)
        if changed or configured != ' '.join(expected):
            _run('systemctl', 'daemon-reload')
        if running and old_argv != expected:
            # A service deliberately stopped for pairing stays stopped, even when the
            # stop races this network event. Its next normal start picks up the name.
            restart_attempted = True
            try:
                _run('systemctl', '--job-mode=fail', 'try-restart', UNIT)
            except RuntimeError:
                if not _stopping():
                    raise
        if name is None:
            # Keep a comment-only drop-in until the default is active. It also lets a
            # new process resume if this operation is interrupted during restoration.
            _replace(None)
    except (OSError, RuntimeError):
        if changed or restart_attempted:
            rollback = previous
            if restart_attempted and old_argv == [BINARY]:
                rollback = None
            elif (restart_attempted and old_argv and len(old_argv) == 3 and
                  old_argv[:2] == [BINARY, '--name'] and re.fullmatch(MANAGED_NAME_PATTERN, old_argv[2])):
                # The daemon may still be using the previous name after an interrupted
                # update; recover the process that was actually running.
                rollback = _named_dropin(old_argv[2])
            _replace(rollback)
            _run('systemctl', 'daemon-reload')
            # Only recover a failed start that we requested. Never start an inactive
            # unit that is deliberately stopped for maintenance or pairing.
            if restart_attempted and _unit_state().get('ActiveState') == 'failed':
                _run('systemctl', '--job-mode=fail', 'start', UNIT)
        raise
    return True
