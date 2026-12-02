"""ZERO power actions and the fixed HD1910 torque-off write."""
import json
import os
import socket
import subprocess
import sys


def run(*args, timeout=5):
    result = subprocess.run(args, capture_output=True, text=True, timeout=timeout)
    if result.returncode:
        raise RuntimeError((result.stderr or result.stdout or '系统电源指令失败')[-1500:])
    return result.stdout


def release_servos(fd, extra_ids=()):
    """Feetech SYNC_WRITE register 40=0. A broadcast has no servo replies."""
    ids = {1, *range(10, 15), *range(20, 25), *range(30, 35)}
    ids.update(i for i in extra_ids if type(i) is int and 0 <= i < 254 and i != 200)
    ordered = sorted(ids)
    # Each ID takes two parameter bytes; the protocol length field is one byte.
    for start in range(0, len(ordered), 125):
        group = ordered[start:start+125]
        body = bytes((254, 4 + 2*len(group), 0x83, 40, 1)) + bytes(v for i in group for v in (i, 0))
        frame = b'\xff\xff' + body + bytes((~sum(body) & 255,))
        if os.write(fd, frame) != len(frame):
            raise OSError('卸力指令发送不完整')


def release_idle_uart(port='/dev/ttyS2', lock_path='/run/microduck-service-management.lock'):
    import fcntl
    import termios
    with open(lock_path, 'a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        fd = os.open(port, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
        exclusive = False
        try:
            # Both robotd and the bench worker lock the TTY. A privileged open
            # alone is insufficient to claim it during a service transition.
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            fcntl.ioctl(fd, termios.TIOCEXCL)
            exclusive = True
            attr = termios.tcgetattr(fd)
            attr[0] = attr[1] = attr[3] = 0
            attr[2] = termios.CLOCAL | termios.CREAD | termios.CS8
            attr[4] = attr[5] = termios.B1000000
            termios.tcsetattr(fd, termios.TCSANOW, attr)
            release_servos(fd)
        finally:
            try:
                if exclusive: fcntl.ioctl(fd, termios.TIOCNXCL)
            finally:
                os.close(fd)


def release_bench_or_idle(path='/run/microduck-maintenance.sock'):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as peer:
        peer.settimeout(.5)
        try:
            peer.connect(path)
        except (FileNotFoundError, ConnectionRefusedError):
            release_idle_uart()
            return True
        peer.sendall(b'{"action":"shutdown-relax"}\n')
        with peer.makefile('rb') as reader:
            reply = json.loads(reader.readline(4096))
        return isinstance(reply, dict) and reply.get('sent') is True


def shutdown(release, runner=run):
    if release not in ('relaxed', 'unconfirmed', 'bench-or-idle'):
        raise ValueError('关机参数无效')
    sent = release == 'relaxed'
    if release == 'bench-or-idle':
        try:
            sent = release_bench_or_idle()
        except Exception:
            # A missing UART, failed termios call or lost worker reply cannot veto OS shutdown.
            sent = False
    runner('/usr/bin/systemctl', '--no-block', 'poweroff', timeout=5)
    return {'accepted':True, 'scheduled':True, 'shutdown_requested':True,
            'shutdown_path':'relax.systemctl',
            'message':'关机已提交' if sent else '卸力未确认，关机已提交'}


def power(action, runner=run):
    if action != 'reboot':
        raise ValueError('电源操作无效')
    runner('/usr/bin/systemctl','--no-block','reboot',timeout=5)
    return {'power_action':action,'scheduled':True,'delay_seconds':0,
            'verified_by':'systemctl accepted power request',
            'message':'Zero 重启指令已直接提交'}


if __name__=='__main__':
    try:
        result = shutdown(sys.argv[2]) if sys.argv[1] == 'shutdown' else power(sys.argv[1])
        print(json.dumps(result, ensure_ascii=False))
    except Exception as exc: print(str(exc),file=sys.stderr);sys.exit(1)
