//! NetworkManager over D-Bus. Linux only.
//!
//! `zbus` rather than the `dbus` crate: pure Rust, so no vendored C, and NM's settings are a
//! nested `a{sa{sv}}` that `zvariant` expresses without ceremony. The cost is that the shipped
//! artifact now carries two D-Bus stacks — `btd` links libdbus through `bluer` — which is real
//! and worth revisiting if `bluer` ever grows a `zbus` backend, or if the BlueZ calls turn out
//! small enough to hand-roll.
//!
//! **Untested against a real NetworkManager.** It type-checks for aarch64; every claim here is
//! intent until it runs on the board.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use duck_ipc_proto as proto;
use futures::StreamExt;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use crate::net::{Net, NetResult};

/// Values from NetworkManager's own `nm-dbus-interface.h`, read from upstream rather than
/// remembered. These are the numbers that make "you typed the password wrong" reportable, which
/// is the entire reason NM was chosen over netplan — so they are named, not inlined.
///
/// Named `ids` rather than `nm`: a module repeating its own file's name is what clippy's
/// `module_inception` objects to, and `ids::ids::REASON_NO_SECRETS` read no better than this does.
mod ids {
    pub const DEVICE_TYPE_WIFI: u32 = 2;

    pub const STATE_UNAVAILABLE: u32 = 20;
    pub const STATE_DISCONNECTED: u32 = 30;
    pub const STATE_ACTIVATED: u32 = 100;
    pub const STATE_FAILED: u32 = 120;

    /// `NM_ACTIVE_CONNECTION_STATE_*` — the state of one *activation attempt*, which is a different
    /// question from the device's state. See `connect`.
    pub const ACTIVE_ACTIVATED: u32 = 2;
    pub const ACTIVE_DEACTIVATING: u32 = 3;
    pub const ACTIVE_DEACTIVATED: u32 = 4;

    /// The device is asking for a key. NM passes through this on a rejected passphrase before it
    /// gives up, and the transition carries the reason the property no longer holds.
    pub const STATE_NEED_AUTH: u32 = 60;
    pub const REASON_NO_SECRETS: u32 = 7;
    pub const REASON_SUPPLICANT_DISCONNECT: u32 = 8;
    pub const REASON_SUPPLICANT_TIMEOUT: u32 = 11;
    pub const REASON_SSID_NOT_FOUND: u32 = 53;
    pub const REASON_IP_CONFIG_UNAVAILABLE: u32 = 5;

    /// `NM_802_11_AP_SEC_KEY_MGMT_PSK`
    pub const SEC_KEY_MGMT_PSK: u32 = 0x100;
    /// `NM_802_11_AP_SEC_KEY_MGMT_802_1X`
    pub const SEC_KEY_MGMT_802_1X: u32 = 0x200;
    /// `NM_802_11_AP_SEC_KEY_MGMT_SAE`
    pub const SEC_KEY_MGMT_SAE: u32 = 0x400;
    /// `NM_802_11_AP_FLAGS_PRIVACY`
    pub const AP_FLAGS_PRIVACY: u32 = 0x1;
}

/// How long to wait for a join to resolve one way or the other.
///
/// Association is quick; DHCP is what takes time on a busy network. Long enough to succeed on a
/// slow one, short enough that a phone gets an answer instead of a spinner — and a `Timeout` is
/// a reportable outcome rather than a hang, which is the point.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(45);

/// 换配置前等网卡真的停下来要多久。
///
/// 正常只要几百毫秒；这个上限只是保证「网卡卡住」不会把配网也卡住。
const DISCONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// How long to wait for a requested scan to complete before answering with what NM already has.
///
/// A sweep of both bands takes a few seconds on this radio. The cap matters because a client is
/// blocked on the reply: `duckctl` allows 60s for a scan, so this must stay well inside that.
const SCAN_WAIT: Duration = Duration::from_secs(10);
/// How often `LastScan` is re-read while waiting.
const SCAN_POLL: Duration = Duration::from_millis(250);

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
trait Manager {
    fn get_devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;

    #[zbus(name = "AddAndActivateConnection")]
    fn add_and_activate_connection(
        &self,
        connection: HashMap<&str, HashMap<&str, Value<'_>>>,
        device: &zbus::zvariant::ObjectPath<'_>,
        specific_object: &zbus::zvariant::ObjectPath<'_>,
    ) -> zbus::Result<(OwnedObjectPath, OwnedObjectPath)>;

    #[zbus(name = "ActivateConnection")]
    fn activate_connection(
        &self,
        connection: &OwnedObjectPath,
        device: &zbus::zvariant::ObjectPath<'_>,
        specific_object: &zbus::zvariant::ObjectPath<'_>,
    ) -> zbus::Result<OwnedObjectPath>;
}

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.Device",
    default_service = "org.freedesktop.NetworkManager"
)]
trait Device {
    #[zbus(property)]
    fn device_type(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn interface(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn state_reason(&self) -> zbus::Result<(u32, u32)>;
    /// Every state transition, with the reason for it.
    ///
    /// The only reliable source of "the passphrase was rejected". Reading the `StateReason`
    /// *property* after an activation fails gives reason 0: by then NM has moved the device on —
    /// usually back to autoconnecting the previous profile — and the reason for the failure is gone.
    /// A wrong key reported as `other` tells a phone nothing, when it is the one failure the user
    /// can actually fix.
    ///
    /// Named `device_state_changed` because the `state` property already generates a
    /// `receive_state_changed` for property changes, and the two would collide.
    #[zbus(signal, name = "StateChanged")]
    fn device_state_changed(&self, new_state: u32, old_state: u32, reason: u32)
    -> zbus::Result<()>;
    #[zbus(property, name = "Ip4Config")]
    fn ip4_config(&self) -> zbus::Result<OwnedObjectPath>;
    #[zbus(property, name = "Ip6Config")]
    fn ip6_config(&self) -> zbus::Result<OwnedObjectPath>;
}

/// One activation attempt, as opposed to the device it happens on.
///
/// The distinction is the whole point: a device stays `ACTIVATED` on the network it is already using
/// while a *new* activation fails beside it.
#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.Connection.Active",
    default_service = "org.freedesktop.NetworkManager"
)]
trait ActiveConnection {
    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;
}

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.Device.Wireless",
    default_service = "org.freedesktop.NetworkManager"
)]
trait Wireless {
    fn request_scan(&self, options: HashMap<&str, Value<'_>>) -> zbus::Result<()>;
    fn get_all_access_points(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
    #[zbus(property)]
    fn hw_address(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn active_access_point(&self) -> zbus::Result<OwnedObjectPath>;
    /// Milliseconds (CLOCK_BOOTTIME) at which the last scan finished; -1 if none ever has.
    ///
    /// The only way to know a `RequestScan` has *completed*, which the method itself does not tell
    /// you — see `scan`.
    #[zbus(property)]
    fn last_scan(&self) -> zbus::Result<i64>;
}

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.AccessPoint",
    default_service = "org.freedesktop.NetworkManager"
)]
trait AccessPoint {
    #[zbus(property)]
    fn ssid(&self) -> zbus::Result<Vec<u8>>;
    #[zbus(property)]
    fn strength(&self) -> zbus::Result<u8>;
    #[zbus(property)]
    fn flags(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn rsn_flags(&self) -> zbus::Result<u32>;
    #[zbus(property)]
    fn wpa_flags(&self) -> zbus::Result<u32>;
}

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.IP4Config",
    default_service = "org.freedesktop.NetworkManager"
)]
trait Ip4Config {
    #[zbus(property)]
    fn address_data(&self) -> zbus::Result<Vec<HashMap<String, OwnedValue>>>;
}

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.IP6Config",
    default_service = "org.freedesktop.NetworkManager"
)]
trait Ip6Config {
    #[zbus(property)]
    fn address_data(&self) -> zbus::Result<Vec<HashMap<String, OwnedValue>>>;
}

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.Settings",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager/Settings"
)]
trait Settings {
    fn list_connections(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
}

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager.Settings.Connection",
    default_service = "org.freedesktop.NetworkManager"
)]
trait Connection {
    fn get_settings(&self) -> zbus::Result<HashMap<String, HashMap<String, OwnedValue>>>;
    fn delete(&self) -> zbus::Result<()>;
}

pub struct NetworkManager {
    bus: zbus::Connection,
}

impl NetworkManager {
    pub async fn new() -> zbus::Result<Self> {
        Ok(Self {
            bus: zbus::Connection::system().await?,
        })
    }

    /// The first wifi device NM knows about.
    ///
    /// `None` is a real answer, not an error: on a board still running netplan, NM manages no
    /// wifi device at all, and that reports as `Unavailable` rather than a failure — which is a
    /// provisioning problem the caller can be told about (`scripts/migrate-network.sh`).
    async fn wifi_device(&self) -> NetResult<Option<OwnedObjectPath>> {
        let manager = ManagerProxy::new(&self.bus).await.map_err(bus_err)?;
        for path in manager.get_devices().await.map_err(bus_err)? {
            let device = DeviceProxy::builder(&self.bus)
                .path(&path)
                .map_err(bus_err)?
                .build()
                .await
                .map_err(bus_err)?;
            if device.device_type().await.unwrap_or(0) == ids::DEVICE_TYPE_WIFI {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }

    async fn first_address(&self, addresses: Vec<HashMap<String, OwnedValue>>) -> Option<String> {
        addresses
            .first()
            .and_then(|entry| entry.get("address").cloned())
            .and_then(|value| String::try_from(value).ok())
    }

    /// Which stored profile, if any, is for this SSID.
    /// Every saved profile for `ssid` — plural, deliberately.
    ///
    /// NetworkManager permits duplicate connection ids, so "the profile for this SSID" is not a
    /// thing that exists. Returning `Option` was wrong in a way that mattered: `net.forget` removed
    /// one of two profiles and reported success, leaving a stale one with an outdated key that NM
    /// would happily autoconnect with later.
    async fn saved_connections(&self, ssid: &str) -> NetResult<Vec<OwnedObjectPath>> {
        let settings = SettingsProxy::new(&self.bus).await.map_err(bus_err)?;
        let mut matches = Vec::new();
        for path in settings.list_connections().await.map_err(bus_err)? {
            let connection = ConnectionProxy::builder(&self.bus)
                .path(&path)
                .map_err(bus_err)?
                .build()
                .await
                .map_err(bus_err)?;
            let Ok(config) = connection.get_settings().await else {
                continue;
            };

            // The SSID lives as raw bytes under the wifi section, because an SSID is not
            // required to be UTF-8. Ours are compared as text, which is what a user typed.
            let stored = config
                .get("802-11-wireless")
                .and_then(|section| section.get("ssid"))
                .and_then(|value| Vec::<u8>::try_from(value.clone()).ok())
                .and_then(|bytes| String::from_utf8(bytes).ok());

            if stored.as_deref() == Some(ssid) {
                matches.push(path);
            }
        }
        Ok(matches)
    }

    /// Every SSID that has a saved profile, as a set.
    ///
    /// `scan` used to ask `saved_connections` once per access point, which re-enumerated every NM
    /// profile and fetched each one's settings — N times over. One pass instead, because a scan is
    /// already the slowest call in this API and it is answered while a client waits.
    async fn saved_ssids(&self) -> NetResult<HashSet<String>> {
        let settings = SettingsProxy::new(&self.bus).await.map_err(bus_err)?;
        let mut ssids = HashSet::new();
        for path in settings.list_connections().await.map_err(bus_err)? {
            let connection = ConnectionProxy::builder(&self.bus)
                .path(&path)
                .map_err(bus_err)?
                .build()
                .await
                .map_err(bus_err)?;
            let Ok(config) = connection.get_settings().await else {
                continue;
            };
            if let Some(ssid) = config
                .get("802-11-wireless")
                .and_then(|section| section.get("ssid"))
                .and_then(|value| Vec::<u8>::try_from(value.clone()).ok())
                .and_then(|bytes| String::from_utf8(bytes).ok())
            {
                ssids.insert(ssid);
            }
        }
        Ok(ssids)
    }

    /// Delete every saved profile for `ssid`. Returns how many went.
    async fn delete_saved(&self, ssid: &str) -> NetResult<usize> {
        let paths = self.saved_connections(ssid).await?;
        let mut deleted = 0;
        for path in &paths {
            let connection = ConnectionProxy::builder(&self.bus)
                .path(path)
                .map_err(bus_err)?
                .build()
                .await
                .map_err(bus_err)?;
            connection.delete().await.map_err(bus_err)?;
            deleted += 1;
        }
        Ok(deleted)
    }
}

fn bus_err(e: impl std::fmt::Display) -> String {
    format!("NetworkManager D-Bus call failed: {e}")
}

/// AP security flags → what a client needs to know to ask for the right thing.
fn security_of(flags: u32, rsn: u32, wpa: u32) -> proto::Security {
    let key_mgmt = rsn | wpa;
    if key_mgmt & ids::SEC_KEY_MGMT_802_1X != 0 {
        proto::Security::Enterprise
    } else if key_mgmt & ids::SEC_KEY_MGMT_SAE != 0 {
        proto::Security::Wpa3Sae
    } else if key_mgmt & ids::SEC_KEY_MGMT_PSK != 0 {
        proto::Security::WpaPsk
    } else if flags & ids::AP_FLAGS_PRIVACY != 0 {
        // Privacy bit set but no WPA/RSN key management: WEP, which nothing should still be
        // using. Reported so a client can say "too old to join" rather than failing obscurely.
        proto::Security::Wep
    } else {
        proto::Security::Open
    }
}

/// A device state and reason → why the join failed.
///
/// This mapping is the payoff for choosing NetworkManager: `BadKey` is a distinct, actionable
/// answer, and no other stack on the board reports it.
fn failure_of(state: u32, reason: u32) -> (proto::ConnectFailure, Option<String>) {
    let detail = Some(format!("NetworkManager state {state}, reason {reason}"));
    let failure = match reason {
        ids::REASON_NO_SECRETS => proto::ConnectFailure::BadKey,
        ids::REASON_SSID_NOT_FOUND => proto::ConnectFailure::NotFound,
        ids::REASON_SUPPLICANT_TIMEOUT
        | ids::REASON_SUPPLICANT_DISCONNECT
        | ids::REASON_IP_CONFIG_UNAVAILABLE => proto::ConnectFailure::Timeout,
        _ => proto::ConnectFailure::Other,
    };
    (failure, detail)
}

/// wlan0 的旧 systemd-networkd 配置是换网后「连上但上不了网」的根因：
/// 静态默认路由 metric 0 会压过 NM 的 DHCP 路由，旧 DNS 也会留在 resolved 里。
/// 这些配置在 NetworkManager 接管 Wi-Fi 后没有存在意义，换网前统一停用。
fn disable_networkd_wlan_configs() -> usize {
    // /etc 是持久配置（本机旧静态文件就在这里）；/run 是 netplan 等生成的临时配置。
    let changed = disable_networkd_wlan_in(Path::new("/etc/systemd/network"))
        + disable_networkd_wlan_in(Path::new("/run/systemd/network"));
    if changed > 0 {
        let _ = std::process::Command::new("networkctl")
            .arg("reload")
            .status();
    }
    changed
}

fn disable_networkd_wlan_in(dir: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut changed = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("network") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if !matches_wlan(&text) {
            continue;
        }
        let disabled = path.with_extension("network.duck-disabled");
        match std::fs::rename(&path, &disabled) {
            Ok(()) => {
                changed += 1;
                tracing::warn!(
                    path = %path.display(),
                    disabled = %disabled.display(),
                    "disabled networkd wlan config before switching wifi"
                );
            }
            Err(error) => {
                tracing::warn!(path = %path.display(), %error, "cannot disable networkd wlan config")
            }
        }
    }
    changed
}

fn matches_wlan(text: &str) -> bool {
    let mut in_match = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            in_match = line.eq_ignore_ascii_case("[Match]");
            continue;
        }
        if !in_match {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if !key.trim().eq_ignore_ascii_case("Name") {
            continue;
        }
        if value
            .split_whitespace()
            .any(|name| name == "wlan0" || name.starts_with("wl"))
        {
            return true;
        }
    }
    false
}

/// Dotted quad → the big-endian `u32` NM's settings carry.
///
/// Strict on purpose. `192.168.110.256` read leniently becomes `192.168.110.0`, and a profile
/// holding that is a robot that boots onto an address nobody is looking for — with BLE as the
/// only way back in.
fn parse_ipv4(text: &str) -> Option<u32> {
    let parts: Vec<&str> = text.trim().split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    let mut value: u32 = 0;
    for part in parts {
        if part.is_empty() || part.len() > 3 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let octet: u32 = part.parse().ok()?;
        if octet > 255 {
            return None;
        }
        value = (value << 8) | octet;
    }
    Some(value)
}

/// Back to the canonical dotted form, so a gateway typed as `192.168.110.001` still reads
/// `192.168.110.1` in the `nmcli` output a support call asks for.
fn dotted(value: u32) -> String {
    format!(
        "{}.{}.{}.{}",
        value >> 24,
        (value >> 16) & 0xff,
        (value >> 8) & 0xff,
        value & 0xff
    )
}

/// The `ipv4` half of an NM settings dictionary, or the reason the configuration is unusable.
///
/// Validated before NM sees it because NM writes what it is given into a root-only profile that
/// `autoconnect` then uses on every boot: a bad address is not a failed call, it is a robot that
/// comes up unreachable.
fn static_ipv4(cfg: &proto::Ipv4Config) -> Result<HashMap<&'static str, Value<'static>>, String> {
    let address = parse_ipv4(&cfg.address)
        .ok_or_else(|| format!("`{}` is not an IPv4 address", cfg.address))?;
    if !(1..=32).contains(&cfg.prefix) {
        return Err(format!("the prefix {} is outside 1-32", cfg.prefix));
    }

    let mut settings: HashMap<&'static str, Value<'static>> = HashMap::new();
    settings.insert("method", Value::from("manual"));

    // `address-data` and not the older `addresses`, whose tuple also carries a per-address
    // gateway that `gateway` below states once. The type is `aa{sv}` — a list of vardicts, each
    // with `address` and `prefix` — and getting that wrong is not a rejected *property*: NM
    // fails to parse the whole settings dictionary, `802-11-wireless` included, and reports
    // `A 'wireless' setting is required if no AP path was given` from the device. That is how
    // this was found, on a board, after the profile it replaced had already been deleted.
    let mut entry: HashMap<&'static str, Value<'static>> = HashMap::new();
    entry.insert("address", Value::from(dotted(address)));
    entry.insert("prefix", Value::from(u32::from(cfg.prefix)));
    settings.insert("address-data", Value::from(vec![entry]));

    if let Some(gateway) = cfg
        .gateway
        .as_deref()
        .map(str::trim)
        .filter(|g| !g.is_empty())
    {
        let gateway =
            parse_ipv4(gateway).ok_or_else(|| format!("`{gateway}` is not an IPv4 gateway"))?;
        settings.insert("gateway", Value::from(dotted(gateway)));
    }

    // `dns` (`au`) rather than the newer `dns-data` (`as`): NM 1.40 and later accept both, older
    // ones accept only this, and this daemon ships to boards that are not all the same vintage.
    //
    // The u32 is **native-endian**, not the big-endian value the dotted quad reads as. NM stores
    // the address bytes in a `guint32` and hands `nm_inet4_ntop` a pointer to them, so the value
    // has to have those bytes in memory: sending `0xC0A86E01` for 192.168.110.1 lands in the
    // profile as `1.110.168.192`. Corrected on a board, against NM 1.52, after seeing exactly
    // that.
    let mut dns: Vec<u32> = Vec::new();
    for entry in &cfg.dns {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let parsed =
            parse_ipv4(entry).ok_or_else(|| format!("`{entry}` is not an IPv4 resolver"))?;
        dns.push(u32::from_ne_bytes(parsed.to_be_bytes()));
    }
    if !dns.is_empty() {
        settings.insert("dns", Value::from(dns));
    }

    Ok(settings)
}

#[async_trait]
impl Net for NetworkManager {
    async fn status(&self) -> NetResult<proto::NetStatusResult> {
        let Some(path) = self.wifi_device().await? else {
            return Ok(proto::NetStatusResult {
                state: proto::NetState::Unavailable,
                ssid: None,
                signal: None,
                ip4: None,
                ip6: None,
                mac: None,
                iface: None,
            });
        };

        let device = DeviceProxy::builder(&self.bus)
            .path(&path)
            .map_err(bus_err)?
            .build()
            .await
            .map_err(bus_err)?;
        let wireless = WirelessProxy::builder(&self.bus)
            .path(&path)
            .map_err(bus_err)?
            .build()
            .await
            .map_err(bus_err)?;

        let raw_state = device.state().await.unwrap_or(ids::STATE_UNAVAILABLE);
        let state = match raw_state {
            ids::STATE_ACTIVATED => proto::NetState::Connected,
            ids::STATE_UNAVAILABLE => proto::NetState::Unavailable,
            ids::STATE_DISCONNECTED | ids::STATE_FAILED => proto::NetState::Disconnected,
            // Everything between disconnected and activated is "still trying", and a client
            // should poll rather than conclude anything.
            _ => proto::NetState::Connecting,
        };

        let (mut ssid, mut signal) = (None, None);
        if let Ok(ap_path) = wireless.active_access_point().await
            && ap_path.as_str() != "/"
            && let Ok(ap) = AccessPointProxy::builder(&self.bus)
                .path(&ap_path)
                .map_err(bus_err)?
                .build()
                .await
        {
            ssid = ap
                .ssid()
                .await
                .ok()
                .and_then(|bytes| String::from_utf8(bytes).ok());
            signal = ap.strength().await.ok();
        }

        let mut ip4 = None;
        if let Ok(config_path) = device.ip4_config().await
            && config_path.as_str() != "/"
            && let Ok(config) = Ip4ConfigProxy::builder(&self.bus)
                .path(&config_path)
                .map_err(bus_err)?
                .build()
                .await
            && let Ok(addresses) = config.address_data().await
        {
            ip4 = self.first_address(addresses).await;
        }

        let mut ip6 = None;
        if let Ok(config_path) = device.ip6_config().await
            && config_path.as_str() != "/"
            && let Ok(config) = Ip6ConfigProxy::builder(&self.bus)
                .path(&config_path)
                .map_err(bus_err)?
                .build()
                .await
            && let Ok(addresses) = config.address_data().await
        {
            ip6 = self.first_address(addresses).await;
        }

        Ok(proto::NetStatusResult {
            state,
            ssid,
            signal,
            ip4,
            ip6,
            mac: wireless.hw_address().await.ok(),
            iface: device.interface().await.ok(),
        })
    }

    async fn scan(&self) -> NetResult<proto::NetScanResult> {
        let Some(path) = self.wifi_device().await? else {
            return Ok(proto::NetScanResult {
                networks: Vec::new(),
            });
        };
        let wireless = WirelessProxy::builder(&self.bus)
            .path(&path)
            .map_err(bus_err)?
            .build()
            .await
            .map_err(bus_err)?;

        // Wait for the scan to *finish* before reading the list.
        //
        // `RequestScan` returns as soon as NM has accepted the request, not when the radio has swept
        // the channels — and NM prunes access points it has not seen recently, so while associated
        // the cached list often holds nothing but the AP we are on. Reading it on the next line
        // therefore answered with the *previous* scan: the first call listed one network, and an
        // identical second call listed eight. For a client whose whole purpose is picking a network
        // in a new place, "ask twice" is not an acceptable contract.
        //
        // `LastScan` is the completion signal. A rate-limited or refused request is not an error
        // here: NM refuses when a scan just happened, which is precisely when the cache is already
        // fresh, so there is nothing to wait for and the list below is the right answer.
        let before = wireless.last_scan().await.unwrap_or(-1);
        if wireless.request_scan(HashMap::new()).await.is_ok() {
            let deadline = Instant::now() + SCAN_WAIT;
            while Instant::now() < deadline {
                match wireless.last_scan().await {
                    Ok(now) if now != before => break,
                    // The property is gone or unreadable — a device disappearing mid-scan. Return
                    // what the cache has rather than failing a read-only call.
                    Err(_) => break,
                    Ok(_) => tokio::time::sleep(SCAN_POLL).await,
                }
            }
        }

        let saved_ssids = self.saved_ssids().await?;

        let mut networks: Vec<proto::Network> = Vec::new();
        for ap_path in wireless.get_all_access_points().await.map_err(bus_err)? {
            let Ok(ap) = AccessPointProxy::builder(&self.bus)
                .path(&ap_path)
                .map_err(bus_err)?
                .build()
                .await
            else {
                continue;
            };
            let Some(ssid) = ap.ssid().await.ok().and_then(|b| String::from_utf8(b).ok()) else {
                // A hidden network advertises an empty SSID, and one that is not UTF-8 cannot be
                // named in JSON. Skipped rather than shown as a blank row.
                continue;
            };
            if ssid.is_empty() {
                continue;
            }

            let security = security_of(
                ap.flags().await.unwrap_or(0),
                ap.rsn_flags().await.unwrap_or(0),
                ap.wpa_flags().await.unwrap_or(0),
            );
            let signal = ap.strength().await.unwrap_or(0);
            let saved = saved_ssids.contains(&ssid);

            // One entry per SSID, strongest wins. A mesh or a dual-band router presents several
            // access points for one network, and a list with "Pollen" five times is a worse
            // answer than the truth.
            match networks.iter_mut().find(|n| n.ssid == ssid) {
                Some(existing) if existing.signal < signal => existing.signal = signal,
                Some(_) => {}
                None => networks.push(proto::Network {
                    ssid,
                    signal,
                    security,
                    saved,
                }),
            }
        }

        networks.sort_by_key(|n| std::cmp::Reverse(n.signal));
        Ok(proto::NetScanResult { networks })
    }

    async fn connect(
        &self,
        ssid: &str,
        psk: Option<&str>,
        ipv4: Option<&proto::Ipv4Config>,
    ) -> NetResult<proto::ConnectResult> {
        let Some(device_path) = self.wifi_device().await? else {
            return Ok(proto::ConnectResult::Failed {
                reason: proto::ConnectFailure::Unsupported,
                detail: Some(
                    "NetworkManager manages no wifi device; this board may still be on netplan"
                        .into(),
                ),
            });
        };

        // 只有确认 NM 接管了 Wi-Fi，才停用 systemd-networkd 的 wlan 配置。旧静态配置会留下
        // metric 0 的默认路由和旧 DNS，NM 的 DHCP 路由 metric 600 抢不过它：表面连上了新
        // Wi-Fi，实际流量仍走旧网关，云端语音/更新全部超时。纯 netplan/networkd 的板子不能动。
        disable_networkd_wlan_configs();

        // 已保存的网络由 NM 记着密码。手机这次没带新密码时，下面会直接激活旧配置，
        // 而不是删掉再用空密码重建——后者是「每次换网都要重新输密码」的根因。
        let saved_profile = if psk.is_none() {
            self.saved_connections(ssid)
                .await
                .ok()
                .and_then(|paths| paths.into_iter().next())
        } else {
            None
        };

        // Refuse what we cannot do, before changing anything. An enterprise network needs a
        // username and certificate flow this API has no shape for, and half-attempting it would
        // leave a broken profile behind.
        //
        // A missing SSID is refused here too, and this only became trustworthy once `scan` waited
        // for the scan to finish: against the stale cache this check would have rejected every
        // network but the current one.
        match self
            .scan()
            .await?
            .networks
            .iter()
            .find(|n| n.ssid == ssid)
            .cloned()
        {
            Some(found) => {
                if found.security == proto::Security::Enterprise {
                    return Ok(proto::ConnectResult::Failed {
                        reason: proto::ConnectFailure::Unsupported,
                        detail: Some(
                            "802.1X networks need a certificate flow this API lacks".into(),
                        ),
                    });
                }
                if found.security != proto::Security::Open
                    && psk.is_none()
                    && saved_profile.is_none()
                {
                    return Ok(proto::ConnectResult::Failed {
                        reason: proto::ConnectFailure::Unsupported,
                        detail: Some("this network needs a passphrase".into()),
                    });
                }
            }
            None => {
                // NM cannot activate a network the radio cannot see; it fails immediately and, until
                // the fix below, that failure was reported as a *success* naming the network the
                // robot was already on.
                //
                // A hidden SSID is refused by this too. Joining one needs `802-11-wireless.hidden`
                // in the profile and a client that says "this network is hidden", which the API has
                // no shape for yet — refusing beats silently leaving a profile that never connects.
                return Ok(proto::ConnectResult::Failed {
                    reason: proto::ConnectFailure::NotFound,
                    detail: Some(format!(
                        "the robot cannot see {ssid}. Check the name, or move it closer"
                    )),
                });
            }
        }

        // A fixed configuration is validated here, not by NetworkManager: NM takes the settings
        // dictionary as gospel, writes it root-only, and autoconnects with it on every boot. A
        // typo that NM stores would therefore survive the reboot that BLE is the only way out of.
        // Refusing before the profile is replaced also leaves the robot on whatever it is using.
        let static_v4 = match ipv4 {
            None => None,
            Some(cfg) => match static_ipv4(cfg) {
                Ok(settings) => Some(settings),
                Err(detail) => {
                    return Ok(proto::ConnectResult::Failed {
                        reason: proto::ConnectFailure::Unsupported,
                        detail: Some(detail),
                    });
                }
            },
        };

        // 只有「没带新密码 + 没要求改静态 IP」才复用旧配置；改密码或改固定 IP 仍走重建。
        let reuse_saved = if static_v4.is_none() {
            saved_profile
        } else {
            None
        };

        // Replace any profile this SSID already has, rather than adding a second one.
        //
        // `AddAndActivateConnection` always *adds*, and NM allows two profiles with the same id. The
        // path that makes this matter is the ordinary one: a passphrase mistyped on a phone fails
        // with `BadKey`, the user re-sends the right one, and the robot is left carrying both — with
        // no guarantee about which NM autoconnects with after the next reboot. Re-provisioning is
        // how this API is *expected* to be used, so it has to be idempotent in the profile it
        // leaves behind.
        //
        // Deleted before adding, not after: the alternative leaves duplicates behind whenever the
        // add succeeds and the cleanup does not. If the add then fails, the SSID is left with no
        // profile — which is the correct outcome for "this configuration is being replaced" and is
        // reported to the client, rather than a silent half-state.
        //
        // This disconnects the robot if that profile is the active one. Unavoidable: changing a key
        // means re-associating, and a client on BLE is unaffected by design.
        if reuse_saved.is_none() {
            match self.delete_saved(ssid).await {
                Ok(0) => {}
                Ok(n) => tracing::info!(ssid, replaced = n, "replacing saved profile(s)"),
                // Not fatal. A stale profile is a problem for the *next* boot; refusing to connect at
                // all is a problem right now, and a robot in a new place needs to get online.
                Err(e) => tracing::warn!(ssid, error = %e, "could not remove the saved profile(s)"),
            }
        }

        // 等网卡从「上一个配置」里退干净，再开新的 activation。
        //
        // 不等就会撞上 NetworkManager 1.52 自己的一处崩溃：旧 activation 还在 deactivating 时
        // 开始新的，`nm-l3cfg.c` 里 `_l3_acd_defend_type_to_nacd` 会拿一个还没初始化的 ACD
        // defend type 去查表，default 分支是 `nm_assert(0)`，整个 NM 进程 ABRT。在板上复现过
        // （删掉正在用的 profile → 立刻 add+activate），journal 里是
        // `nm:ERROR:../src/core/nm-l3cfg.c:459: assertion failed`，随后 systemd 重启 NM，
        // 客户端只看到一个 45 秒的 timeout。换配置本来就要断开，先等干净是免费的。
        //
        // 有上限而不死等：网卡真卡住时，让后面的 activation 自己去超时、报出原因。
        if reuse_saved.is_none()
            && let Ok(proxy) = DeviceProxy::builder(&self.bus)
                .path(&device_path)
                .map_err(bus_err)?
                .build()
                .await
        {
            let deadline = tokio::time::Instant::now() + DISCONNECT_TIMEOUT;
            loop {
                let state = proxy.state().await.unwrap_or(ids::STATE_DISCONNECTED);
                if state == ids::STATE_DISCONNECTED || state == ids::STATE_UNAVAILABLE {
                    break;
                }
                if tokio::time::Instant::now() >= deadline {
                    tracing::warn!(ssid, state, "device still busy; activating anyway");
                    break;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }

        let manager = ManagerProxy::new(&self.bus).await.map_err(bus_err)?;

        // The settings dictionary NM wants. Only `802-11-wireless.ssid` and the key are ours to
        // state; `autoconnect` defaults on, which is what makes the robot rejoin by itself after
        // a reboot — the property that keeps `configd` out of the reconnect business entirely.
        let mut wireless: HashMap<&str, Value<'_>> = HashMap::new();
        wireless.insert("ssid", Value::from(ssid.as_bytes().to_vec()));
        wireless.insert("mode", Value::from("infrastructure"));

        let mut connection: HashMap<&str, Value<'_>> = HashMap::new();
        connection.insert("id", Value::from(ssid));
        connection.insert("type", Value::from("802-11-wireless"));

        let mut settings: HashMap<&str, HashMap<&str, Value<'_>>> = HashMap::new();
        settings.insert("connection", connection);
        settings.insert("802-11-wireless", wireless);

        if let Some(psk) = psk {
            let mut security: HashMap<&str, Value<'_>> = HashMap::new();
            // `wpa-psk` covers WPA2 and WPA2/WPA3-transition. A WPA3-only network wants `sae`,
            // and NM is lenient enough to negotiate in practice — if a board proves otherwise,
            // this is where the scan's `Security` should choose.
            security.insert("key-mgmt", Value::from("wpa-psk"));
            security.insert("psk", Value::from(psk));
            settings.insert("802-11-wireless-security", security);
        }

        // Static addressing lives in the profile with everything else, so `autoconnect` keeps the
        // robot on the address it was provisioned with — no client, no BLE session, no DHCP lease
        // needed for the robot to come back where the client expects it.
        if let Some(ipv4_settings) = static_v4 {
            settings.insert("ipv4", ipv4_settings);
        }

        let root = zbus::zvariant::ObjectPath::try_from("/").map_err(bus_err)?;
        let device = zbus::zvariant::ObjectPath::try_from(device_path.as_str()).map_err(bus_err)?;

        // Subscribed *before* the activation starts, or the transition that carries the reason has
        // already happened by the time anyone is listening.
        let device_proxy = DeviceProxy::builder(&self.bus)
            .path(&device_path)
            .map_err(bus_err)?
            .build()
            .await
            .map_err(bus_err)?;
        let mut transitions = device_proxy
            .receive_device_state_changed()
            .await
            .map_err(bus_err)?;

        let (added, activation) = match &reuse_saved {
            Some(path) => {
                tracing::info!(ssid, profile = %path, "activating saved profile");
                match manager.activate_connection(path, &device, &root).await {
                    Ok(activation) => (path.clone(), activation),
                    Err(e) => {
                        return Ok(proto::ConnectResult::Failed {
                            reason: proto::ConnectFailure::Other,
                            detail: Some(format!("{e}")),
                        });
                    }
                }
            }
            None => match manager
                .add_and_activate_connection(settings, &device, &root)
                .await
            {
                Ok(paths) => paths,
                Err(e) => {
                    return Ok(proto::ConnectResult::Failed {
                        reason: proto::ConnectFailure::Other,
                        detail: Some(format!("{e}")),
                    });
                }
            },
        };

        // NM returns as soon as activation *starts*, so the outcome has to be waited for. This
        // poll is what turns "config applied" into "associated, addressed, and here is the IP" —
        // the difference that made netplan unusable for provisioning.
        //
        // **Watch the activation, not the device.** This polled the *device* state, and a device
        // stays `ACTIVATED` on the network it is already using while a new activation fails beside
        // it — so `connect("Tehaupoo", "lol")` returned `connected` naming `SFR-e994`, the network
        // the robot had been on all along. Reporting success for a join that never happened is the
        // worst answer available: a phone concludes it has provisioned the robot.
        let deadline = tokio::time::Instant::now() + CONNECT_TIMEOUT;
        let active = ActiveConnectionProxy::builder(&self.bus)
            .path(&activation)
            .map_err(bus_err)?
            .build()
            .await
            .map_err(bus_err)?;

        let mut observed_reason: Option<u32> = None;

        loop {
            // An unreadable state means the object is gone, which NM does when an activation is
            // torn down — a failure, not a reason to keep waiting.
            let state = active.state().await.unwrap_or(ids::ACTIVE_DEACTIVATED);

            if state == ids::ACTIVE_ACTIVATED {
                // 新连接已经拿到地址；把旧的否定缓存清掉，换网后第一次解析立即走新 DNS。
                let _ = std::process::Command::new("resolvectl")
                    .arg("flush-caches")
                    .status();
                let status = self.status().await?;
                return Ok(proto::ConnectResult::Connected {
                    // The requested SSID, not whatever `status` reports. They agree here by
                    // construction, and preferring `status` is what let the old code answer with
                    // the wrong network's name.
                    ssid: ssid.to_owned(),
                    ip4: status.ip4,
                });
            }

            let timed_out = tokio::time::Instant::now() >= deadline;
            if state == ids::ACTIVE_DEACTIVATED || state == ids::ACTIVE_DEACTIVATING || timed_out {
                // The reason seen as it happened, falling back to the property. The property is
                // usually 0 here, which is what made a rejected passphrase report `other`.
                let reason = match observed_reason {
                    Some(reason) => reason,
                    None => {
                        let (_, reason) = device_proxy.state_reason().await.unwrap_or((0, 0));
                        reason
                    }
                };
                // NM's reason survives a timeout too: "still authenticating after 45s" and
                // "waiting for DHCP" are different problems.
                let (failure, detail) = failure_of(ids::STATE_FAILED, reason);

                // Take the profile back out. NM keeps what `AddAndActivateConnection` added even
                // when the activation fails, so a mistyped passphrase would otherwise leave a saved
                // profile that autoconnect retries forever — and leave `net.status` claiming the
                // network is `saved`.
                // 复用的旧配置失败时不要删：保留它，UI 会弹密码框；用户输入新密码后走重建路径。
                if reuse_saved.is_none() {
                    if let Ok(connection) = ConnectionProxy::builder(&self.bus)
                        .path(&added)
                        .map_err(bus_err)?
                        .build()
                        .await
                    {
                        let _ = connection.delete().await;
                    }
                }

                return Ok(proto::ConnectResult::Failed {
                    reason: if timed_out {
                        proto::ConnectFailure::Timeout
                    } else {
                        failure
                    },
                    detail,
                });
            }

            // Wait for either a transition or the next poll tick, so a reason that appears between
            // ticks is still recorded. `NEED_AUTH` counts: on a rejected key NM passes through it
            // with `NO_SECRETS` and only later reaches `FAILED`, sometimes with the reason cleared.
            tokio::select! {
                () = tokio::time::sleep(Duration::from_millis(500)) => {}
                Some(transition) = transitions.next() => {
                    if let Ok(args) = transition.args()
                        && (*args.new_state() == ids::STATE_FAILED
                            || *args.new_state() == ids::STATE_NEED_AUTH)
                        && *args.reason() != 0
                    {
                        tracing::debug!(
                            new_state = *args.new_state(),
                            reason = *args.reason(),
                            "device transition"
                        );
                        observed_reason = Some(*args.reason());
                    }
                }
            }
        }
    }

    async fn forget(&self, ssid: &str) -> NetResult<proto::ForgetResult> {
        let deleted = self.delete_saved(ssid).await?;
        Ok(proto::ForgetResult {
            removed: deleted > 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The security mapping decides whether a client asks for a password, and which kind. Pure
    /// arithmetic on NM's flags, so it is testable without a bus — and worth testing, because
    /// getting `Open` wrong for a secured network means silently attempting an unauthenticated
    /// join.
    #[test]
    fn security_flags_map_to_what_a_client_must_ask_for() {
        assert_eq!(security_of(0, 0, 0), proto::Security::Open);
        assert_eq!(
            security_of(ids::AP_FLAGS_PRIVACY, 0, 0),
            proto::Security::Wep
        );
        assert_eq!(
            security_of(ids::AP_FLAGS_PRIVACY, ids::SEC_KEY_MGMT_PSK, 0),
            proto::Security::WpaPsk
        );
        assert_eq!(
            security_of(ids::AP_FLAGS_PRIVACY, 0, ids::SEC_KEY_MGMT_PSK),
            proto::Security::WpaPsk
        );
        assert_eq!(
            security_of(ids::AP_FLAGS_PRIVACY, ids::SEC_KEY_MGMT_SAE, 0),
            proto::Security::Wpa3Sae
        );
        assert_eq!(
            security_of(ids::AP_FLAGS_PRIVACY, ids::SEC_KEY_MGMT_802_1X, 0),
            proto::Security::Enterprise
        );

        // A WPA2/WPA3 transition AP advertises both; SAE wins, because a client offering SAE
        // gets the better of the two and PSK still works underneath.
        assert_eq!(
            security_of(
                ids::AP_FLAGS_PRIVACY,
                ids::SEC_KEY_MGMT_PSK | ids::SEC_KEY_MGMT_SAE,
                0
            ),
            proto::Security::Wpa3Sae
        );
        // Enterprise outranks everything: attempting a PSK join there cannot work.
        assert_eq!(
            security_of(
                ids::AP_FLAGS_PRIVACY,
                ids::SEC_KEY_MGMT_PSK | ids::SEC_KEY_MGMT_802_1X,
                0
            ),
            proto::Security::Enterprise
        );
    }

    /// Strict parsing is the difference between "one failed call" and "a profile that boots the
    /// robot onto an address nobody is looking for".
    #[test]
    fn addresses_parse_strictly() {
        assert_eq!(parse_ipv4("192.168.110.50"), Some(0xC0A8_6E32));
        assert_eq!(parse_ipv4(" 0.0.0.0 "), Some(0));
        assert_eq!(dotted(0xC0A8_6E32), "192.168.110.50");

        for bad in [
            "192.168.110",
            "192.168.110.50.1",
            "192.168.110.256",
            "192.168..1",
            "192.168.110.-1",
            "192.168.110.1o",
            "",
        ] {
            assert_eq!(parse_ipv4(bad), None, "{bad} should not parse");
        }
    }

    /// The `ipv4` settings NM is handed, and the refusals that keep a typo out of a saved profile.
    #[test]
    fn a_fixed_configuration_becomes_nm_settings() {
        let cfg = proto::Ipv4Config {
            address: "192.168.110.50".into(),
            prefix: 24,
            gateway: Some("192.168.110.001".into()),
            dns: vec!["192.168.110.1".into(), " ".into()],
        };
        let settings = static_ipv4(&cfg).unwrap();
        assert_eq!(settings.get("method").unwrap(), &Value::from("manual"));
        assert_eq!(
            settings.get("gateway").unwrap(),
            &Value::from("192.168.110.1"),
            "a gateway is normalised, not echoed"
        );
        assert!(
            settings.contains_key("dns"),
            "the blank resolver is dropped"
        );

        // The signature is the test. `aau` here — the older `addresses` shape, which is what a
        // reasonable person reaches for — makes NM reject the *entire* settings dictionary and
        // answer from the device with "a 'wireless' setting is required if no AP path was
        // given", which reads like a bug in the wifi half of this function and is not.
        let address_data = settings.get("address-data").unwrap();
        assert_eq!(address_data.value_signature().to_string(), "aa{sv}");
        let mut expected: HashMap<&str, Value<'_>> = HashMap::new();
        expected.insert("address", Value::from("192.168.110.50"));
        // The prefix is a uint32, not a string NM would have to parse.
        expected.insert("prefix", Value::from(24u32));
        assert_eq!(address_data, &Value::from(vec![expected]));

        // No gateway and no DNS is a link with no router, which is legal — just an address.
        let bare = proto::Ipv4Config {
            address: "10.0.0.2".into(),
            prefix: 8,
            gateway: None,
            dns: Vec::new(),
        };
        let settings = static_ipv4(&bare).unwrap();
        assert!(!settings.contains_key("gateway"));
        assert!(!settings.contains_key("dns"));

        // A resolver is sent native-endian, so that the value's *memory* is the address: NM
        // prints the u32 through `inet4_ntop`, and the big-endian integer comes out reversed
        // (`1.110.168.192`). Pinned because that bug is invisible until the profile is read back.
        let dns = static_ipv4(&proto::Ipv4Config {
            address: "192.168.110.50".into(),
            prefix: 24,
            gateway: None,
            dns: vec!["192.168.110.1".into()],
        })
        .unwrap();
        assert_eq!(
            dns.get("dns").unwrap(),
            &Value::from(vec![u32::from_ne_bytes([192, 168, 110, 1])])
        );

        // Every one of these is refused with a message a client can act on, before the profile
        // currently in use is replaced.
        let broken = [
            (
                proto::Ipv4Config {
                    address: "192.168.110.300".into(),
                    ..bare.clone()
                },
                "address",
            ),
            (
                proto::Ipv4Config {
                    prefix: 0,
                    ..bare.clone()
                },
                "prefix",
            ),
            (
                proto::Ipv4Config {
                    prefix: 33,
                    ..bare.clone()
                },
                "prefix",
            ),
            (
                proto::Ipv4Config {
                    gateway: Some("192.168.110".into()),
                    ..bare.clone()
                },
                "gateway",
            ),
            (
                proto::Ipv4Config {
                    dns: vec!["name.local".into()],
                    ..bare.clone()
                },
                "resolver",
            ),
        ];
        for (cfg, needle) in broken {
            let err = static_ipv4(&cfg).unwrap_err();
            assert!(err.contains(needle), "{err} should mention {needle}");
        }
    }

    /// The reason mapping is why NetworkManager was chosen over netplan, so the one that matters
    /// most is pinned: a rejected key must be `BadKey` and nothing else.
    #[test]
    fn a_rejected_key_is_reported_as_bad_key() {
        let (failure, detail) = failure_of(ids::STATE_FAILED, ids::REASON_NO_SECRETS);
        assert_eq!(failure, proto::ConnectFailure::BadKey);
        // The detail carries NM's raw numbers for a support ticket, but is never the primary
        // message a user sees.
        assert!(detail.unwrap().contains("reason 7"));

        assert_eq!(
            failure_of(ids::STATE_FAILED, ids::REASON_SSID_NOT_FOUND).0,
            proto::ConnectFailure::NotFound
        );
        assert_eq!(
            failure_of(ids::STATE_FAILED, ids::REASON_SUPPLICANT_TIMEOUT).0,
            proto::ConnectFailure::Timeout
        );
        // An unmapped reason must not masquerade as a wrong password — that would send a user
        // round a loop retyping a key that was already correct.
        assert_eq!(
            failure_of(ids::STATE_FAILED, 999).0,
            proto::ConnectFailure::Other
        );
    }

    #[test]
    fn networkd_wlan_match_is_narrow() {
        assert!(matches_wlan("[Match]\nName=wlan0\n"));
        assert!(matches_wlan("[Match]\nName=wl*\n"));
        assert!(matches_wlan("[Match]\nName=eth0 wlan0\n"));
        assert!(!matches_wlan("[Match]\nName=eth0\n"));
        assert!(!matches_wlan("[Network]\nAddress=192.168.110.240/23\n"));
        // Name= outside [Match] must not count.
        assert!(!matches_wlan("[Network]\nName=wlan0\n"));
    }

    #[test]
    fn disables_only_wlan_network_files() {
        let dir = std::env::temp_dir().join(format!("configd-net-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("25-wlan0.network"),
            "[Match]\nName=wlan0\n\n[Network]\nAddress=192.168.110.240/23\nGateway=192.168.110.1\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("20-eth.network"),
            "[Match]\nName=eth0\n\n[Network]\nDHCP=yes\n",
        )
        .unwrap();

        assert_eq!(disable_networkd_wlan_in(&dir), 1);
        assert!(!dir.join("25-wlan0.network").exists());
        let disabled = dir.join("25-wlan0.network.duck-disabled");
        assert!(disabled.exists());
        assert!(
            std::fs::read_to_string(&disabled)
                .unwrap()
                .contains("192.168.110.240")
        );
        assert!(dir.join("20-eth.network").exists());
        // Idempotent: nothing left to disable.
        assert_eq!(disable_networkd_wlan_in(&dir), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
