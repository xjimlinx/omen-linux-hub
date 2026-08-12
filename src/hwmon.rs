//! Temperature sensor discovery via `/sys/class/hwmon` and thermal zones.
//!
//! Mirrors `common/hwmon_controller.py`:
//! - coretemp/k10temp/zenpower/... are primary CPU sensors
//! - HP WMI (`hp`) is a fan/power driver whose thermal regs are often bogus,
//!   so it is only used as a fallback when no primary CPU sensor exists
//! - nvidia/amdgpu/... are GPU sensors
//! - values <= 0°C or > 115°C are rejected (covers the -273000 phantom)

use std::fs;
use std::path::Path;
use std::process::Command;

const HWMON_PATH: &str = "/sys/class/hwmon";
const THERMAL_ZONE_PATH: &str = "/sys/class/thermal";
const MIN_TEMP_C: f64 = 1.0;
const MAX_TEMP_C: f64 = 115.0;

// Reliable CPU sensor drivers. Note: `acpitz` is NOT here — on HP laptops
// the ACPI thermal zone reports a misleading ~97°C constant instead of the
// real CPU temperature, so it is only used as a last-resort fallback.
const CPU_DRIVER_MARKERS: [&str; 6] = [
    "coretemp", "k10temp", "zenpower", "amd_energy", "thinkpad", "cpu_thermal",
];
const GPU_DRIVER_MARKERS: [&str; 4] = ["nvidia", "nouveau", "amdgpu", "radeon"];
// Unreliable fallback CPU sources (used only when no primary sensor exists)
const FALLBACK_CPU_MARKERS: [&str; 2] = ["acpitz", "hp"];

#[derive(Default, Clone)]
pub struct Sensors {
    pub cpu: Vec<String>,
    pub gpu: Vec<String>,
}

/// Read a single temperature file in millidegrees, returning °C or None if bogus.
fn read_temperature_file(path: &str) -> Option<f64> {
    let content = fs::read_to_string(path).ok()?;
    let trimmed = content.trim();
    // Accept only digit strings (optionally with a leading '-')
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
        return None;
    }
    let value: i64 = trimmed.parse().ok()?;
    if value <= 0 {
        // Covers -273000 (0 Kelvin phantom) and uninitialized 0
        return None;
    }
    let temp = value as f64 / 1000.0;
    if (MIN_TEMP_C..=MAX_TEMP_C).contains(&temp) {
        Some(temp)
    } else {
        None
    }
}

/// Scan a hwmon dir for `temp*_input` files.
fn temp_input_files(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("temp") && name.ends_with("_input") {
                out.push(entry.path().to_string_lossy().into_owned());
            }
        }
    }
    out.sort();
    out
}

/// Discover CPU and GPU temperature sensors.
pub fn discover_sensors() -> Sensors {
    let mut sensors = Sensors::default();
    let mut primary_cpu_dirs: Vec<String> = Vec::new();
    let mut fallback_cpu_dirs: Vec<String> = Vec::new();

    // Pass 1: hwmon
    if let Ok(entries) = fs::read_dir(HWMON_PATH) {
        for entry in entries.flatten() {
            let dir = entry.path();
            let name_path = dir.join("name");
            let name = fs::read_to_string(&name_path)
                .unwrap_or_default()
                .trim()
                .to_lowercase();

            if CPU_DRIVER_MARKERS.iter().any(|m| name.contains(m)) {
                primary_cpu_dirs.push(dir.to_string_lossy().into_owned());
            } else if FALLBACK_CPU_MARKERS.iter().any(|m| name.contains(m)) {
                fallback_cpu_dirs.push(dir.to_string_lossy().into_owned());
            }

            if GPU_DRIVER_MARKERS.iter().any(|m| name.contains(m)) {
                for suffix in ["temp1_input", "temp2_input"] {
                    let p = dir.join(suffix);
                    let ps = p.to_string_lossy().into_owned();
                    if p.exists() && !sensors.gpu.contains(&ps) {
                        sensors.gpu.push(ps);
                    }
                }
            }
        }
    }

    for d in &primary_cpu_dirs {
        add_cpu_sensor_paths(&mut sensors, d, false);
    }

    // Fallback CPU sources (acpitz / hp-wmi) only when no primary sensor
    if sensors.cpu.is_empty() {
        for d in &fallback_cpu_dirs {
            add_cpu_sensor_paths(&mut sensors, d, true);
        }
    }

    // Pass 2: thermal zones — x86_pkg/cpu/soc are real; acpitz is fallback
    let mut fallback_zones: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(THERMAL_ZONE_PATH) {
        for entry in entries.flatten() {
            let dir = entry.path();
            let type_path = dir.join("type");
            let temp_path = dir.join("temp");
            let zone_type = fs::read_to_string(&type_path)
                .unwrap_or_default()
                .trim()
                .to_lowercase();

            let temp_ps = temp_path.to_string_lossy().into_owned();
            if !temp_path.exists() {
                continue;
            }

            let is_real_cpu = ["x86_pkg", "cpu", "soc"]
                .iter()
                .any(|m| zone_type.contains(m));
            let is_fallback_cpu = zone_type.contains("acpitz");
            let is_gpu = ["gpu", "nvidia"].iter().any(|m| zone_type.contains(m));

            if is_real_cpu && !sensors.cpu.contains(&temp_ps) {
                sensors.cpu.push(temp_ps.clone());
            } else if is_fallback_cpu && !fallback_zones.contains(&temp_ps) {
                fallback_zones.push(temp_ps.clone());
            }
            if is_gpu && !sensors.gpu.contains(&temp_ps) {
                sensors.gpu.push(temp_ps);
            }
        }
    }

    // acpitz thermal zone as a last resort only
    if sensors.cpu.is_empty() {
        for z in fallback_zones {
            if !sensors.cpu.contains(&z) {
                sensors.cpu.push(z);
            }
        }
    }

    sensors
}

fn add_cpu_sensor_paths(sensors: &mut Sensors, dir: &str, is_hp_wmi: bool) {
    for path in temp_input_files(Path::new(dir)) {
        if sensors.cpu.contains(&path) {
            continue;
        }
        // Pre-validate HP WMI sensor (often reports -273°C phantom)
        if is_hp_wmi && read_temperature_file(&path).is_none() {
            continue;
        }
        sensors.cpu.push(path);
    }
}

/// Return the highest valid CPU temperature (°C) across all sensors.
pub fn cpu_temperature(sensors: &Sensors) -> Option<f64> {
    max_temperature(&sensors.cpu)
}

/// Return the highest valid GPU temperature (°C) across all sensors.
/// Falls back to `nvidia-smi` when no hwmon GPU sensor exists (common on
/// NVIDIA Optimus laptops where the driver exposes no hwmon node).
pub fn gpu_temperature(sensors: &Sensors) -> Option<f64> {
    if let Some(t) = max_temperature(&sensors.gpu) {
        return Some(t);
    }
    nvidia_gpu_temperature()
}

/// Query the NVIDIA GPU temperature via nvidia-smi.
fn nvidia_gpu_temperature() -> Option<f64> {
    nvidia_smi_query("temperature.gpu")
}

/// GPU usage percentage (0-100) via nvidia-smi.
pub fn gpu_usage() -> Option<f64> {
    nvidia_smi_query("utilization.gpu")
}

fn nvidia_smi_query(field: &str) -> Option<f64> {
    let output = Command::new("nvidia-smi")
        .args([
            format!("--query-gpu={field}"),
            "--format=csv,noheader,nounits".to_string(),
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines().next()?.trim().parse::<f64>().ok()
}

fn max_temperature(paths: &[String]) -> Option<f64> {
    paths
        .iter()
        .filter_map(|p| read_temperature_file(p))
        .fold(None, |best, t| match best {
            None => Some(t),
            Some(b) => Some(if t > b { t } else { b }),
        })
}
