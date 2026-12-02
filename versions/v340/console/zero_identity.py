"""Generate the device key used by the SSH client and browser sessions."""
import os
from pathlib import Path
import re
import secrets
import tempfile


def device_key(directory):
    state = Path(directory)
    state.mkdir(mode=0o700, parents=True, exist_ok=True)
    key_file = state / 'access.key'
    try:
        text = key_file.read_text(encoding='ascii').strip()
    except FileNotFoundError:
        fd, temp = tempfile.mkstemp(prefix='.new-key-', dir=state)
        try:
            with os.fdopen(fd, 'w', encoding='ascii') as stream:
                stream.write(secrets.token_urlsafe(32) + '\n')
                stream.flush()
                os.fsync(stream.fileno())
            try:
                os.link(temp, key_file)
            except FileExistsError:
                pass  # Another startup finished the same first boot.
        finally:
            os.unlink(temp)
        text = key_file.read_text(encoding='ascii').strip()
    if not re.fullmatch('[A-Za-z0-9_-]{43}', text):
        raise ValueError('设备访问密钥损坏，请检查 ' + str(key_file))
    return text
