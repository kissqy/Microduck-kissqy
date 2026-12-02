"""Show the duck's Wi-Fi address in the Bluetooth adapter name while it is discoverable."""
import asyncio
import ipaddress
import json
import signal
import sys
from pathlib import Path

# The offline wheel is shipped with the device application.
_WHEEL = Path(__file__).parent / 'resources/mobile-network/dbus_next-0.2.3-py3-none-any.whl'
sys.path.insert(0, str(_WHEEL))
from dbus_next import BusType, DBusError, Message, MessageFlag, MessageType, Variant
from dbus_next.aio import MessageBus
from mobile_btd_name import NAME_PREFIX, sync_btd_name
from mobile_discovery import read_json, save_json

BLUEZ = 'org.bluez'
ADAPTER = 'org.bluez.Adapter1'
DBUS = 'org.freedesktop.DBus'
OBJECTS = DBUS + '.ObjectManager'
PROPERTIES = DBUS + '.Properties'
CACHE = Path('/run/microduck-mobile/discovery-net.json')
JOURNAL = Path('/var/lib/microduck-mobile/bluetooth-name.json')
INSTALLED = Path('/opt/microduck-mobile/current')
# Set the timeout before enabling discovery; restore the properties in reverse order.
TYPES = {'Alias':'s', 'DiscoverableTimeout':'u', 'Discoverable':'b'}


def advertised_name(state_file):
    try:
        net = json.loads(state_file.read_text(encoding='utf-8'))
        if isinstance(net, dict) and net.get('mode') == 'client' and isinstance(net.get('ip'), str):
            return f"{NAME_PREFIX} {ipaddress.IPv4Address(net['ip'])}"
    except (FileNotFoundError, ValueError):
        pass
    return None


def read_name_journal(path):
    try:
        # Passing bytes lets the JSON decoder recognize UTF-8, UTF-16 and UTF-32.
        records = json.loads(path.read_bytes())
        if not isinstance(records, dict):
            raise ValueError('expected a JSON object')
        return records
    except FileNotFoundError:
        return {}
    except ValueError as exc:
        backup = path.with_suffix(path.suffix + '.invalid')
        path.replace(backup)
        print(f'Cannot read Bluetooth name journal ({exc}); saved original at {backup}', flush=True)
        return {}


async def request(bus, owner, path, interface, member, signature='', body=None):
    msg = Message(destination=owner, path=path, interface=interface, member=member,
                  signature=signature, body=body or [], flags=MessageFlag.NO_AUTOSTART)
    reply = await asyncio.wait_for(bus.call(msg), 8)
    if reply.message_type == MessageType.ERROR:
        raise DBusError(reply.error_name, str(reply.body[0]) if reply.body else reply.error_name)
    return reply


class NameBroadcaster:
    def __init__(self, bus, state_file, journal_file=JOURNAL):
        self.bus = bus
        self.state_file = state_file
        self.journal_file = journal_file
        self.records = read_name_journal(journal_file)
        self.changed = asyncio.Event()
        self.changed.set()
        self.active = None
        self.last_status = None
        self.last_network_name = object()
        self.btd_owns_name = False

    def status(self, message):
        if message != self.last_status:
            print(message, flush=True)
            self.last_status = message

    def save(self):
        if self.records:
            save_json(self.journal_file, self.records)
        else:
            self.journal_file.unlink(missing_ok=True)

    def on_signal(self, msg):
        if msg.message_type != MessageType.SIGNAL:
            return
        if msg.interface == DBUS and msg.member == 'NameOwnerChanged' and msg.body[0] == BLUEZ:
            self.active = None
            self.changed.set()
        elif msg.interface == OBJECTS and msg.member in ('InterfacesAdded', 'InterfacesRemoved'):
            if ADAPTER in msg.body[1]:
                if msg.member == 'InterfacesRemoved' and self.active and msg.body[0] == self.active[1]:
                    self.active = None
                self.changed.set()
        elif msg.interface == PROPERTIES and msg.member == 'PropertiesChanged':
            iface, fields, invalidated = msg.body
            if iface == ADAPTER and ('Powered' in fields or 'Powered' in invalidated):
                if self.active and msg.path == self.active[1] and not getattr(fields.get('Powered'), 'value', False):
                    self.active = None
                self.changed.set()

    async def set_property(self, owner, path, key, value):
        await request(self.bus, owner, path, PROPERTIES, 'Set', 'ssv',
                      [ADAPTER, key, Variant(TYPES[key], value)])

    async def publish(self, owner, path, props, name, newly_powered):
        address = props['Address']
        record = self.records.setdefault(address, {
            'before': {key: props[key] for key in TYPES}, 'owned': {}})
        before, owned = record['before'], record['owned']
        changes = {}
        desired = {'DiscoverableTimeout':0, 'Discoverable':True}
        if not self.btd_owns_name:
            desired = {'Alias':name, **desired}
        for key, value in desired.items():
            current = props[key]
            if current == value:
                continue
            past = owned.get(key, [])
            if current not in past and (current != before[key] or (past and not newly_powered)):
                # Another adapter user changed this property; leave their value in place.
                continue
            changes[key] = value
            # Record intent before D-Bus: a crash between replacing the IP and receiving
            # its reply can leave either the preceding or the requested name on disk.
            owned[key] = ([current] if current in past else []) + [value]
        if changes:
            self.save()
            for key, value in changes.items():
                await self.set_property(owner, path, key, value)
            if any(len(owned[key]) > 1 for key in changes):
                for key, value in changes.items():
                    owned[key] = [value]
                self.save()
        if all(changes.get(key, props[key]) == value for key, value in desired.items()):
            label = 'btd display name configured: ' if self.btd_owns_name else 'Bluetooth adapter alias: '
            self.status(label + name)
        else:
            self.status('Bluetooth adapter settings changed by another application')

    async def restore(self, owner, path, props):
        address = props['Address']
        record = self.records[address]
        for key in reversed(TYPES):
            if key == 'Alias' and self.btd_owns_name:
                continue
            original = record['before'][key]
            if props[key] != original and props[key] in record['owned'].get(key, []):
                await self.set_property(owner, path, key, original)
        del self.records[address]
        self.save()

    async def reconcile(self, stop=False):
        name = None if stop else advertised_name(self.state_file)
        if not stop and name != self.last_network_name:
            update = asyncio.create_task(asyncio.to_thread(sync_btd_name, name))
            try:
                self.btd_owns_name = await asyncio.shield(update)
            except asyncio.CancelledError:
                self.btd_owns_name = await update
                raise
            self.last_network_name = name
        try:
            reply = await request(self.bus, BLUEZ, '/', OBJECTS, 'GetManagedObjects')
        except DBusError as exc:
            if exc.type in (DBUS + '.Error.ServiceUnknown', DBUS + '.Error.NameHasNoOwner'):
                self.active = None
                self.status('Waiting for BlueZ')
                return
            raise
        adapters = {}
        for path, interfaces in sorted(reply.body[0].items()):
            if ADAPTER in interfaces:
                adapters[path] = {key:v.value for key,v in interfaces[ADAPTER].items()}
        chosen = next((p for p, props in adapters.items() if props['Powered']), None) if name else None
        for path, props in adapters.items():
            if path != chosen and props['Address'] in self.records:
                await self.restore(reply.sender, path, props)
        if chosen is None:
            self.active = None
            self.status('Waiting for a powered Bluetooth adapter' if name else 'Waiting for a Wi-Fi client address')
            return
        identity = reply.sender, chosen, adapters[chosen]['Address']
        await self.publish(reply.sender, chosen, adapters[chosen], name, identity != self.active)
        self.active = identity

    async def run(self):
        self.bus.add_message_handler(self.on_signal)
        for rule in ("sender='org.freedesktop.DBus',member='NameOwnerChanged',arg0='org.bluez'",
                     "sender='org.bluez',interface='" + OBJECTS + "'",
                     f"sender='org.bluez',interface='{PROPERTIES}',member='PropertiesChanged',arg0='{ADAPTER}'"):
            await request(self.bus, DBUS, '/org/freedesktop/DBus', DBUS, 'AddMatch', 's', ["type='signal'," + rule])
        while True:
            await self.changed.wait()
            self.changed.clear()
            try:
                await self.reconcile()
            except RuntimeError as exc:
                self.status(str(exc))
            except DBusError as exc:
                self.status(f'BlueZ: {exc.type}: {exc.text}')


async def serve(state_file, journal_file=JOURNAL):
    bus = await MessageBus(bus_type=BusType.SYSTEM).connect()
    broadcaster = NameBroadcaster(bus, state_file, journal_file)
    loop = asyncio.get_running_loop()
    stop = asyncio.Event()
    loop.add_signal_handler(signal.SIGHUP, broadcaster.changed.set)
    loop.add_signal_handler(signal.SIGTERM, stop.set)
    worker = asyncio.create_task(broadcaster.run())
    disconnect = asyncio.ensure_future(bus.wait_for_disconnect())
    stopping = asyncio.create_task(stop.wait())
    try:
        done, _ = await asyncio.wait((worker, disconnect, stopping), return_when=asyncio.FIRST_COMPLETED)
        for task in done:
            task.result()
        if disconnect in done and not stop.is_set():
            raise ConnectionError('Bluetooth system bus disconnected')
    finally:
        worker.cancel()
        stopping.cancel()
        await asyncio.gather(worker, stopping, return_exceptions=True)
        try:
            if stop.is_set() and not disconnect.done():
                await broadcaster.reconcile(stop=True)
        finally:
            bus.disconnect()
            # The installer selects the next release before stopping this worker.
            # On downgrade, hand naming back to the stock daemon. A restart of
            # this release keeps the same btd process and its BLE connections.
            if stop.is_set() and broadcaster.btd_owns_name and INSTALLED.is_dir():
                selected_version = read_json(INSTALLED / 'DEPLOYMENT-IDENTITY.json').get('console_version')
                if selected_version in ('1.0.338', '1.0.339') or not (INSTALLED / 'mobile_btd_name.py').is_file():
                    await asyncio.to_thread(sync_btd_name, None)


def main(state_file=CACHE, journal_file=JOURNAL):
    asyncio.run(serve(state_file, journal_file))


if __name__ == '__main__':
    main()
