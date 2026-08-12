//! System information gathering (DMI, OS, CPU, GPU).
//!
//! Mirrors `platform_service.py` GetSystemInfo + `omen-cli.py` info command.

use std::fs;
use std::process::Command;
use std::sync::Mutex;

use crate::sysfs;

fn read_first_line(path: &str) -> String {
    fs::read_to_string(path)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn read_file(path: &str) -> String {
    fs::read_to_string(path)
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "Unknown".to_string())
}

/// DMI value, checking both /sys/class and /sys/devices paths.
fn dmi(name: &str) -> String {
    for base in ["/sys/class/dmi/id", "/sys/devices/virtual/dmi/id"] {
        let path = format!("{base}/{name}");
        if std::path::Path::new(&path).exists() {
            return read_file(&path);
        }
    }
    "Unknown".to_string()
}

/// Operating system pretty name from /etc/os-release.
pub fn os_name() -> String {
    let content = fs::read_to_string("/etc/os-release").unwrap_or_default();
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
            return rest.trim_matches('"').to_string();
        }
    }
    "Unknown OS".to_string()
}

/// Kernel release string (uname -r).
pub fn kernel() -> String {
    Command::new("uname")
        .arg("-r")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "Unknown".to_string())
}

/// CPU model name from /proc/cpuinfo.
pub fn cpu_name() -> String {
    let content = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("model name") {
            // "/proc/cpuinfo" lines look like "model name\t: Intel..."
            return rest
                .trim()
                .trim_start_matches(':')
                .trim()
                .to_string();
        }
    }
    "Unknown CPU".to_string()
}

/// GPU names from lspci (VGA/3D controllers).
pub fn gpu_names() -> Vec<String> {
    let mut gpus = Vec::new();
    if let Ok(output) = Command::new("lspci").output() {
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            // Only real display controllers: VGA or 3D controller class.
            // Avoid matching "3D" inside unrelated strings (e.g. "SanDisk Ultra 3D").
            let is_gpu = line.contains("VGA compatible controller")
                || line.contains("3D controller")
                || line.contains("Display controller");
            if is_gpu {
                if let Some((_, name)) = line.split_once(": ") {
                    let clean = name
                        .replace("Advanced Micro Devices, Inc. [AMD/ATI]", "AMD")
                        .replace("NVIDIA Corporation", "NVIDIA")
                        .split("(rev")
                        .next()
                        .unwrap_or(name)
                        .trim()
                        .to_string();
                    gpus.push(clean);
                }
            }
        }
    }
    gpus
}

/// Complete system information struct.
#[derive(Default)]
pub struct SystemInfo {
    pub host: String,
    pub board_id: String,
    pub os: String,
    pub kernel: String,
    pub cpu: String,
    pub gpu: String,
    pub bios_version: String,
    pub bios_date: String,
}

/// Gather all system information.
pub fn gather() -> SystemInfo {
    SystemInfo {
        host: dmi("product_name"),
        board_id: dmi("board_name"),
        os: os_name(),
        kernel: kernel(),
        cpu: cpu_name(),
        gpu: gpu_names().join(" / "),
        bios_version: dmi("bios_version"),
        bios_date: dmi("bios_date"),
    }
}

/// Read the board ID (4 hex chars) for capability matching.
pub fn board_id() -> String {
    dmi("board_name").trim().to_string()
}

/// Memory usage snapshot from /proc/meminfo.
#[derive(Default)]
pub struct MemoryInfo {
    pub total_kb: u64,
    pub available_kb: u64,
    pub used_kb: u64,
    pub used_percent: f64,
}

/// Read memory usage from /proc/meminfo.
pub fn memory_info() -> MemoryInfo {
    let content = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mut total = 0u64;
    let mut available = 0u64;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total = parse_kb(rest);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            available = parse_kb(rest);
        }
    }
    let used = total.saturating_sub(available);
    let used_percent = if total > 0 {
        used as f64 / total as f64 * 100.0
    } else {
        0.0
    };
    MemoryInfo {
        total_kb: total,
        available_kb: available,
        used_kb: used,
        used_percent,
    }
}

fn parse_kb(s: &str) -> u64 {
    s.trim()
        .split_whitespace()
        .next()
        .unwrap_or("0")
        .parse()
        .unwrap_or(0)
}

// ── CPU usage (sampled from /proc/stat) ──────────────────────────────────

static CPU_PREV: Mutex<Option<(u64, u64)>> = Mutex::new(None);

/// Read (total, idle) CPU jiffies from the first /proc/stat line.
fn read_cpu_times() -> (u64, u64) {
    let content = fs::read_to_string("/proc/stat").unwrap_or_default();
    let line = content.lines().find(|l| l.starts_with("cpu ")).unwrap_or("");
    let fields: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse().ok())
        .collect();
    let total: u64 = fields.iter().sum();
    // idle = idle + iowait
    let idle = fields.get(3).copied().unwrap_or(0) + fields.get(4).copied().unwrap_or(0);
    (total, idle)
}

/// CPU usage percentage (0-100), sampled since the previous call.
pub fn cpu_usage() -> f64 {
    let (total, idle) = read_cpu_times();
    let mut prev = CPU_PREV.lock().unwrap();
    let usage = match *prev {
        Some((ptotal, pidle)) => {
            let dt = total.saturating_sub(ptotal);
            let di = idle.saturating_sub(pidle);
            if dt > 0 {
                ((dt - di) as f64 / dt as f64 * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            }
        }
        None => 0.0,
    };
    *prev = Some((total, idle));
    usage
}

/// Check if this is an OMEN or Victus (mirrors gui/utils.py detect_model_type).
pub fn detect_model_type() -> &'static str {
    for dmi_file in [
        "/sys/class/dmi/id/product_name",
        "/sys/class/dmi/id/product_family",
        "/sys/devices/virtual/dmi/id/product_name",
        "/sys/devices/virtual/dmi/id/product_family",
    ] {
        let name = sysfs::read_str(dmi_file, "").to_lowercase();
        if name.contains("victus") {
            return "victus";
        }
        if name.contains("omen") {
            return "omen";
        }
    }
    "omen"
}

/// Read the first line helper is used above; keep read_first_line referenced.
#[allow(dead_code)]
fn _unused() {
    let _ = read_first_line("/etc/os-release");
}
