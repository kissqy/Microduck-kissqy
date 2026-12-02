//! Single-shot HLS midpoint, executed by the commissioning UART owner.
use super::{Bus, Calibration, JOINT_IDS, json};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::Path,
    time::{Duration, Instant},
};

#[derive(Serialize, Deserialize)]
struct Invalidation {
    version: u8,
    invalidated_ids: BTreeSet<u8>,
}

fn replace(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension(format!("midpoint.{}.tmp", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&tmp)?;
    let result = (|| {
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&tmp, path)?;
        fs::File::open(path.parent().unwrap_or(Path::new(".")))?.sync_all()
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

fn invalidate(c: &mut Calibration, id: u8) -> bool {
    let Some(joint) = c.joints.iter_mut().find(|j| j.id == id) else {
        return false;
    };
    let changed = joint.calibrated || c.motion_enabled;
    joint.calibrated = false;
    c.motion_enabled = false;
    changed
}

// Retain each file's own zero, direction and limits. The marker is also used by numbering.
fn invalidate_saved(path: &Path, calibration: &mut Calibration, id: u8) -> Result<(), String> {
    let marker = path.with_file_name("hd1910-midpoint-invalidated.json");
    let saved = path.with_extension("saved.toml");
    let err = |e: std::io::Error| e.to_string();
    let mut record: Invalidation = match fs::read(&marker) {
        Ok(b) => serde_json::from_slice(&b).map_err(|e| e.to_string())?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Invalidation {
            version: 1,
            invalidated_ids: BTreeSet::new(),
        },
        Err(e) => return Err(err(e)),
    };
    if record.version != 1 {
        return Err("中位保护记录版本未知".into());
    }
    if record.invalidated_ids.insert(id) {
        replace(
            &marker,
            &serde_json::to_vec(&record).map_err(|e| e.to_string())?,
        )
        .map_err(err)?;
    }
    let mut updated = calibration.clone();
    let changed = invalidate(&mut updated, id);
    let mut prior: Calibration = match fs::read_to_string(&saved) {
        Ok(s) => toml::from_str(&s).map_err(|e| e.to_string())?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => calibration.clone(),
        Err(e) => return Err(err(e)),
    };
    if invalidate(&mut prior, id) || !saved.exists() {
        replace(
            &saved,
            toml::to_string_pretty(&prior)
                .map_err(|e| e.to_string())?
                .as_bytes(),
        )
        .map_err(err)?;
    }
    if changed || !path.exists() {
        replace(
            path,
            toml::to_string_pretty(&updated)
                .map_err(|e| e.to_string())?
                .as_bytes(),
        )
        .map_err(err)?;
    }
    *calibration = updated;
    Ok(())
}

fn word(bus: &mut Bus, id: u8, address: u8) -> Result<u16, String> {
    let b = bus.read(id, address, 2).map_err(|e| e.to_string())?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

fn eeprom_lock(bus: &mut Bus, id: u8, value: u8) -> Result<(), String> {
    // The write can succeed even when the status packet is lost.
    let _ = bus.write(id, 55, &[value]);
    if bus.read(id, 55, 1).map_err(|e| e.to_string())? != [value] {
        return Err(format!("ID {id} EEPROM 锁状态读回不一致"));
    }
    Ok(())
}

pub(super) fn run(
    bus: &mut Bus,
    calibration: &mut Calibration,
    path: &Path,
    ids: &[u8],
    id: u8,
) -> Result<Value, String> {
    if !JOINT_IDS.contains(&id) || !ids.contains(&id) {
        return Err("请选择已编号的关节".into());
    }
    let identities = bus.midpoint_identities(ids).map_err(|e| e.to_string())?;
    for (other, data) in &identities {
        if *other != id && data[7] == id {
            return Err(format!("ID {other} 的副 ID 与 {id} 冲突"));
        }
    }
    let identity = bus.read(id, 0, 8).map_err(|e| e.to_string())?;
    if identity[0] != 3
        || !(43..=59).contains(&identity[1])
        || identity[2] != 0
        || identity[3] != 10
        || identity[5] != id
        || identities.get(&id).is_some_and(|v| v != &identity)
    {
        return Err(format!("ID {id} 的 HD1910 身份读回不一致"));
    }
    if bus.read(id, 40, 1).map_err(|e| e.to_string())? != [0] {
        return Err(format!("请先松开 ID {id}"));
    }
    let before = word(bus, id, 56)?;
    if before == 2048 {
        return Ok(
            json!({"servo_id":id, "verified":true, "after_position_raw":2048, "command_count":0}),
        );
    }
    let old_offset = word(bus, id, 31)?;
    let result = (|| {
        eeprom_lock(bus, id, 0)?;
        invalidate_saved(path, calibration, id)?;
        let _ack = bus.set_present_as_midpoint(id); // exactly once, including timeout
        let deadline = Instant::now() + Duration::from_millis(80);
        loop {
            if let (Ok(2048), Ok(offset)) = (word(bus, id, 56), word(bus, id, 31)) {
                if offset != old_offset {
                    return Ok(offset);
                }
            }
            if Instant::now() >= deadline {
                return Err(format!("ID {id} 中位未确认，请检查位置与偏移"));
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    })();
    eeprom_lock(bus, id, 1).map_err(|e| format!("ID {id} EEPROM 回锁未确认：{e}"))?;
    let offset = result?;
    if word(bus, id, 56)? != 2048 || word(bus, id, 31)? != offset {
        return Err(format!("ID {id} 回锁后中位读回不一致"));
    }
    Ok(json!({"servo_id":id, "verified":true, "after_position_raw":2048, "command_count":1}))
}
