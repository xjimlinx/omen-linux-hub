//! Fan control via the hp-wmi hwmon interface.
//!
//! Mirrors `fan_service.py`:
//! - mode is read from `pwm1_enable`: 0=max, 1=custom, 2=auto
//! - `auto` clears `fan*_target` before switching
//! - `max` and `auto` fall back to thermal/platform profile writes

use crate::sysfs;

const HWMON_BASE: &str = "/sys/devices/platform/hp-wmi/hwmon";
const FALLBACK_PLATFORM_PROFILES: [(&str, &str, &str, &str); 2] = [
    // (thermal_profile_path, platform_profile_path, max_value, auto_value)
    ("/sys/devices/platform/hp-wmi/thermal_profile", "/sys/devices/platform/hp-wmi/platform_profile", "1", "0"),
    ("/sys/devices/platform/hp-omen/thermal_profile", "/sys/devices/platform/hp-omen/platform_profile", "1", "0"),
];

/// Locate the hp-wmi hwmon directory, if present.
pub fn find_hwmon_path() -> Option<String> {
    let entries = std::fs::read_dir(HWMON_BASE).ok()?;
    for entry in entries.flatten() {
        let dir = entry.path();
        let name = sysfs::read_str(&dir.join("name").to_string_lossy(), "");
        if name.eq_ignore_ascii_case("hp") || name.eq_ignore_ascii_case("hp_wmi") {
            return Some(dir.to_string_lossy().into_owned());
        }
    }
    // Also check the generic hwmon class as a fallback
    if let Ok(entries) = std::fs::read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            let dir = entry.path();
            let name = sysfs::read_str(&dir.join("name").to_string_lossy(), "");
            if name.eq_ignore_ascii_case("hp") || name.eq_ignore_ascii_case("hp_wmi") {
                return Some(dir.to_string_lossy().into_owned());
            }
        }
    }
    None
}

/// Current fan mode string: "auto", "max", "custom".
///
/// pwm1_enable semantics (hp-wmi): 0 = manual/max, 1 = manual/custom,
/// 2 = auto. On boards like 878A there is no separate `pwm1` file, but
/// `pwm1_enable` still reflects the real mode after a write, so we map
/// the value directly instead of gating on `pwm1` existence.
pub fn read_mode(hwmon_path: &str) -> String {
    let pwm_path = format!("{hwmon_path}/pwm1_enable");
    let val = sysfs::read_int(&pwm_path, 2);
    match val {
        0 => "max".to_string(),
        1 => "custom".to_string(),
        _ => "auto".to_string(),
    }
}

/// Current fan RPM for a given fan index (1-based).
pub fn read_rpm(hwmon_path: &str, fan: u32) -> i64 {
    sysfs::read_int(&format!("{hwmon_path}/fan{fan}_input"), 0)
}

/// Discover how many fans are present (fan1_input, fan2_input, ...).
pub fn fan_count(hwmon_path: &str) -> u32 {
    let mut count = 0;
    for i in 1..=4 {
        if sysfs::exists(&format!("{hwmon_path}/fan{i}_input")) {
            count = i;
        } else {
            break;
        }
    }
    count
}

/// Write a profile to the first existing sysfs path; returns true on success.
fn write_first(paths: &[(&str, &str)]) -> bool {
    for (path, value) in paths {
        if sysfs::exists(path) && sysfs::write(path, value) {
            return true;
        }
    }
    false
}

/// Set the fan mode. Returns true if at least one write succeeded.
pub fn set_mode(hwmon_path: &str, mode: &str) -> bool {
    let pwm_val: i64 = match mode {
        "auto" => 2,
        "max" => 0,
        "custom" | "performance" => 1,
        _ => return false,
    };

    // Clear fan targets before switching to auto
    if mode == "auto" {
        for i in 1..=fan_count(hwmon_path) {
            let target = format!("{hwmon_path}/fan{i}_target");
            if sysfs::exists(&target) {
                let _ = sysfs::write(&target, 0);
            }
        }
    }

    // Primary: pwm1_enable write
    let mut ok = sysfs::write(&format!("{hwmon_path}/pwm1_enable"), pwm_val);

    // Fallback via platform/thermal profile (mirrors fan_service.py)
    match mode {
        "max" => {
            let mut fallbacks: Vec<(&str, &str)> = Vec::new();
            for (thermal, platform, max_v, _auto_v) in FALLBACK_PLATFORM_PROFILES {
                fallbacks.push((thermal, max_v));
                fallbacks.push((platform, "performance"));
            }
            // Also the generic ACPI platform_profile
            fallbacks.push(("/sys/firmware/acpi/platform_profile", "performance"));
            if !ok {
                ok = write_first(&fallbacks);
            }
            // Direct pwm1 write fallback
            if !ok {
                ok = sysfs::write(&format!("{hwmon_path}/pwm1"), 255);
            }
        }
        "auto" => {
            let mut fallbacks: Vec<(&str, &str)> = Vec::new();
            for (thermal, platform, _max_v, auto_v) in FALLBACK_PLATFORM_PROFILES {
                fallbacks.push((thermal, auto_v));
                fallbacks.push((platform, "balanced"));
            }
            fallbacks.push(("/sys/firmware/acpi/platform_profile", "balanced"));
            if !ok {
                ok = write_first(&fallbacks);
            }
            if !ok {
                ok = sysfs::write(&format!("{hwmon_path}/pwm1"), 0);
            }
        }
        _ => {}
    }

    ok
}
