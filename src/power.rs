//! Power profile switching via the ACPI platform_profile interface.
//!
//! Mirrors `power_service.py`:
//! - writes `/sys/firmware/acpi/platform_profile` (or the hp-wmi variant)
//! - power-saver maps to low-power/quiet/cool/power-saver candidates
//! - also writes the HP-specific thermal_profile when present

use crate::sysfs;

const PLATFORM_PROFILE_PATHS: [&str; 2] = [
    "/sys/firmware/acpi/platform_profile",
    "/sys/devices/platform/hp-wmi/platform_profile",
];

const THERMAL_PROFILE_PATHS: [&str; 2] = [
    "/sys/devices/platform/hp-wmi/thermal_profile",
    "/sys/devices/platform/hp-omen/thermal_profile",
];

/// Candidate profile names for a requested profile, in priority order.
fn candidates(profile: &str) -> &'static [&'static str] {
    match profile {
        "performance" => &["performance"],
        "balanced" => &["balanced"],
        "power-saver" => &["low-power", "quiet", "cool", "power-saver", "balanced"],
        _ => &["balanced"],
    }
}

/// Available platform profile choices read from `*_choices`, if any.
fn available_choices(path: &str) -> Vec<String> {
    let raw = sysfs::read_str(&format!("{path}_choices"), "");
    if raw.is_empty() {
        return Vec::new();
    }
    raw.split_whitespace()
        .map(|t| t.trim_matches(|c| c == '[' || c == ']').to_string())
        .collect()
}

/// Read the current active platform profile.
pub fn read_active_profile() -> String {
    for path in PLATFORM_PROFILE_PATHS {
        if sysfs::exists(path) {
            let raw = sysfs::read_str(path, "");
            if !raw.is_empty() {
                return raw;
            }
        }
    }
    "balanced".to_string()
}

/// Set the power profile. Returns true on success.
pub fn set_profile(profile: &str) -> bool {
    let target_candidates = candidates(profile);
    let mut ok = false;

    for path in PLATFORM_PROFILE_PATHS {
        if !sysfs::exists(path) {
            continue;
        }
        let choices = available_choices(path);
        let mut candidates: Vec<&str> = if choices.is_empty() {
            target_candidates.to_vec()
        } else {
            target_candidates
                .iter()
                .filter(|c| choices.iter().any(|ch| ch == *c))
                .copied()
                .collect()
        };
        if candidates.is_empty() && choices.iter().any(|c| c == "balanced") {
            candidates.push("balanced");
        }
        for candidate in candidates {
            if sysfs::write(path, candidate) {
                ok = true;
                break;
            }
        }
    }

    // HP-specific thermal_profile (BIOS reads it to select built-in fan curve)
    let thermal_val = match profile {
        "performance" => "1",
        _ => "0",
    };
    for path in THERMAL_PROFILE_PATHS {
        if sysfs::exists(path) && sysfs::write(path, thermal_val) {
            ok = true;
        }
    }

    ok
}

/// Human-friendly display of a profile name.
pub fn display_name(profile: &str) -> &str {
    match profile {
        "performance" => "Performance",
        "balanced" => "Balanced",
        "power-saver" | "low-power" | "quiet" | "cool" => "Power Saver",
        other => other,
    }
}
