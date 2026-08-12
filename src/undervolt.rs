//! Intel CPU undervolting via the MSR voltage-offset mailbox (0x150).
//!
//! Port of `intel_undervolt.py`. Requires:
//! - root privileges
//! - the `msr` kernel module loaded (`modprobe msr`)
//! - an Intel CPU that exposes the voltage offset mailbox

use std::os::unix::fs::FileExt;

const MSR_VOLTAGE_OFFSETS: u64 = 0x150;
const MSR_TEMP_TARGET: u64 = 0x1a2;

/// Voltage planes (index into the 0x150 mailbox).
pub const PLANES: [(&str, u64); 4] = [
    ("core", 0),
    ("gpu", 1),
    ("cache", 2),
    ("uncore", 3),
];

/// Read an MSR from /dev/cpu/0/msr.
pub fn read_msr(addr: u64) -> Option<u64> {
    let f = std::fs::File::open("/dev/cpu/0/msr").ok()?;
    let mut buf = [0u8; 8];
    f.read_at(&mut buf, addr).ok()?;
    Some(u64::from_le_bytes(buf))
}

/// Write an MSR on all online CPUs.
pub fn write_msr(addr: u64, val: u64) -> bool {
    let mut ok = false;
    if let Ok(entries) = std::fs::read_dir("/dev/cpu") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                continue;
            }
            let path = entry.path().join("msr");
            if let Ok(f) = std::fs::File::open(&path) {
                let buf = val.to_le_bytes();
                if f.write_at(&buf, addr).is_ok() {
                    ok = true;
                }
            }
        }
    }
    ok
}

/// Check whether undervolting is available (msr module loaded).
pub fn available() -> bool {
    std::path::Path::new("/dev/cpu/0/msr").exists()
}

/// Pack a plane-index + optional offset into the 0x150 mailbox value.
fn pack_offset(plane_index: u64, offset: Option<u64>) -> u64 {
    (1 << 63) | (plane_index << 40) | (1 << 36) | ((offset.is_some() as u64) << 32) | offset.unwrap_or(0)
}

/// Convert mV to the 12-bit offset encoding (1.024 mV per unit).
fn convert_offset(mv: i32) -> u64 {
    let units = (mv as f64 * 1.024).round() as i64;
    (units & 0xfff) as u64
}

/// Unpack a 12-bit offset back to mV.
fn unconvert_offset(offset: u64) -> f64 {
    let units = offset as i64;
    // sign-extend 12-bit two's complement
    let signed = if units & 0x800 != 0 { units - 0x1000 } else { units };
    signed as f64 / 1.024
}

/// Read the current offset (mV) for a plane.
pub fn read_offset(plane: &str) -> Option<f64> {
    let (_, idx) = PLANES.iter().find(|(p, _)| *p == plane)?;
    write_msr(MSR_VOLTAGE_OFFSETS, pack_offset(*idx, None));
    let resp = read_msr(MSR_VOLTAGE_OFFSETS)?;
    let offset = resp & 0xfff;
    Some(unconvert_offset(offset))
}

/// Set the voltage offset (mV) for a plane. Negative values undervolt.
pub fn set_offset(plane: &str, mv: i32) -> Result<f64, String> {
    let (_, idx) = PLANES
        .iter()
        .find(|(p, _)| *p == plane)
        .ok_or_else(|| format!("invalid plane '{plane}'"))?;

    let target = convert_offset(mv);
    let write_value = pack_offset(*idx, Some(target));
    if !write_msr(MSR_VOLTAGE_OFFSETS, write_value) {
        return Err("failed to write MSR (is msr module loaded?)".into());
    }

    // Verify by reading back
    let read_mv = read_offset(plane).unwrap_or(0.0);
    Ok(read_mv)
}

/// Read the current temperature target (TjMax) offset from MSR 0x1a2.
pub fn read_temp_target() -> Option<u64> {
    read_msr(MSR_TEMP_TARGET).map(|v| 100 - ((v >> 24) & 0x7f))
}

/// Set the temperature target (TCC offset). `temp` is the target TjMax in °C.
pub fn set_temp_target(temp: u64) -> bool {
    let temp = temp.clamp(85, 100);
    write_msr(MSR_TEMP_TARGET, (100 - temp) << 24)
}
