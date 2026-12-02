"""Cache Wi-Fi IPv4 changes reported by NetworkManager and notify the address broadcaster."""
import argparse
import errno
import fcntl
import json
import os
from pathlib import Path
import socket
import struct
import subprocess
import tempfile

from wifi_manager import split_fields

PORT = 8091
RUNTIME = Path('/run/microduck-mobile')
STATE = Path('/var/lib/microduck-mobile')


def read_json(path):
    try:
        with path.open(encoding='utf-8') as src:
            value = json.load(src)
            return value if isinstance(value, dict) else {}
    except (FileNotFoundError, ValueError):
        return {}


def save_json(path, value):
    with tempfile.NamedTemporaryFile(mode='w', encoding='utf-8', dir=path.parent, delete=False) as handle:
        tmp = Path(handle.name)
        try:
            json.dump(value, handle, ensure_ascii=False)
            handle.flush()
            os.replace(tmp, path)
        finally:
            tmp.unlink(missing_ok=True)


def read_status(runtime=RUNTIME):
    net = read_json(runtime / 'discovery-net.json')
    ip = net.get('ip')
    return {
        'ip': ip,
        'url': f'http://{ip}:{PORT}/' if ip else None,
        'ip_error': net.get('ip_error'),
    }


def interface_ip(interface):
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as peer:
        try:
            result = fcntl.ioctl(peer.fileno(), 0x8915, struct.pack('256s', os.fsencode(interface)[:15]))
        except OSError as exc:
            if exc.errno in (errno.EADDRNOTAVAIL, errno.ENODEV): return ''
            raise
    return socket.inet_ntoa(result[20:24])


def nm(*args):
    result = subprocess.run(['nmcli', *args], capture_output=True, text=True, timeout=4,
                            env={**os.environ,'LC_ALL':'C'})
    if result.returncode:
        raise RuntimeError(result.stderr.strip() or f'nmcli 退出码 {result.returncode}')
    return result.stdout


def current_wifi():
    # NetworkManager may deliver an old queued event after a subsequent roam.
    # The current active connection and kernel address are authoritative.
    rows = nm('-t','-e','yes','-f','UUID,TYPE,DEVICE','connection','show','--active')
    fallback = ('','','')
    for row in rows.splitlines():
        fields = split_fields(row)
        if len(fields) != 3 or fields[1] not in ('wifi','802-11-wireless'):
            continue
        uuid, _, iface = fields
        if not iface or iface == '--':
            continue
        ip = interface_ip(iface)
        if not ip:
            continue
        mode = nm('-g','802-11-wireless.mode','connection','show','uuid',uuid).strip()
        if mode in ('','--','infrastructure'):
            return iface,ip,'client'
        if mode == 'ap' and not fallback[0]:
            fallback = iface,ip,'ap'
    return fallback


def current_ip(runtime=RUNTIME):
    """Find the Wi-Fi IP once for a completed upgrade, even before the first hook."""
    net = read_json(runtime / 'discovery-net.json')
    iface, ip = net.get('interface'), net.get('ip')
    if iface and ip and interface_ip(iface) == ip:
        return ip
    return current_wifi()[1]


def reload_bluetooth():
    subprocess.run(['systemctl', '--no-block', 'try-reload-or-restart',
                    'microduck-mobile-ble.service'], timeout=5, check=False)


def refresh(state=STATE, runtime=RUNTIME, *, disable=False, network=current_wifi, notify=reload_bluetooth):
    with (state / 'discovery.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        cache = runtime / 'discovery-net.json'
        previous = read_json(cache)
        try:
            iface, ip, mode = ('', '', '') if disable else network()
            net = {'interface': iface, 'ip': ip or None, 'mode': mode}
        except (OSError, RuntimeError, subprocess.SubprocessError) as exc:
            net = {'ip_error': str(exc)}
        if net != previous:
            save_json(cache, net)
            old_ip = previous.get('ip') if previous.get('mode') == 'client' else None
            new_ip = net.get('ip') if net.get('mode') == 'client' else None
            if new_ip != old_ip:
                notify()
        return read_status(runtime)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action',choices=('refresh','disable','status'))
    action = parser.parse_args().action
    value = read_status() if action == 'status' else refresh(disable=action=='disable')
    print(json.dumps(value,ensure_ascii=False))
