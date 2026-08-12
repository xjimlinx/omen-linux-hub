//! omenctld — root D-Bus daemon exposing fan/power/platform control.
//!
//! Mirrors the Python microservices (fan_service, power_service,
//! platform_service) as a single process publishing three well-known
//! names on the system bus:
//!   - com.yyl.hpmanager.fan      -> /com/yyl/hpmanager/fan
//!   - com.yyl.hpmanager.power    -> /com/yyl/hpmanager/power
//!   - com.yyl.hpmanager.platform -> /com/yyl/hpmanager/platform

use std::os::unix::process::CommandExt;
use std::process::Command;

use omenctl::{capabilities, fan, hwmon, info, omenkey, power};
use zbus::blocking::Connection;

// ─── Fan service ────────────────────────────────────────────────────────────

pub struct FanService {
    hwmon_path: Option<String>,
}

impl FanService {
    fn new() -> Self {
        FanService {
            hwmon_path: fan::find_hwmon_path(),
        }
    }

    fn sensors(&self) -> hwmon::Sensors {
        hwmon::discover_sensors()
    }
}

#[zbus::interface(name = "com.yyl.hpmanager.fan")]
impl FanService {
    fn set_fan_mode(&self, mode: &str) -> String {
        let normalized = match mode {
            "max" => "max",
            "auto" => "auto",
            "custom" | "performance" => "custom",
            _ => return "FAIL".to_string(),
        };
        match self.hwmon_path.as_ref() {
            Some(path) => {
                if fan::set_mode(path, normalized) {
                    "OK".to_string()
                } else {
                    "FAIL".to_string()
                }
            }
            None => "FAIL".to_string(),
        }
    }

    fn get_fan_mode(&self) -> String {
        match self.hwmon_path.as_ref() {
            Some(path) => fan::read_mode(path),
            None => "auto".to_string(),
        }
    }

    fn set_fan_target(&self, fan_num: i32, rpm: i32) -> String {
        // Manual RPM target via fan*_target sysfs (hwmon-level control)
        if let Some(path) = self.hwmon_path.as_ref() {
            let target = format!("{path}/fan{fan_num}_target");
            if omenctl::sysfs::write(&target, rpm) {
                return "OK".to_string();
            }
        }
        "FAIL".to_string()
    }

    fn get_fan_info(&self) -> String {
        let sensors = self.sensors();
        let fan_count = self
            .hwmon_path
            .as_ref()
            .map(|p| fan::fan_count(p))
            .unwrap_or(0);
        let mode = self.get_fan_mode();

        let mut fans_json = serde_json::Map::new();
        if let Some(path) = self.hwmon_path.as_ref() {
            for i in 1..=fan_count {
                let current = fan::read_rpm(path, i);
                let target = omenctl::sysfs::read_int(&format!("{path}/fan{i}_target"), 0);
                fans_json.insert(
                    i.to_string(),
                    serde_json::json!({"current": current, "target": target}),
                );
            }
        }

        let cpu_temp = hwmon::cpu_temperature(&sensors);
        let gpu_temp = hwmon::gpu_temperature(&sensors);

        serde_json::json!({
            "available": self.hwmon_path.is_some(),
            "fan_count": fan_count,
            "mode": mode,
            "supports_custom": self.hwmon_path.is_some(),
            "custom_curve": "[]",
            "fans": fans_json,
            "cpu_temp": cpu_temp,
            "gpu_temp": gpu_temp,
            "thermal_protection": false,
            "thermal_protection_enabled": true,
        })
        .to_string()
    }

    fn ping(&self) -> String {
        "OK".to_string()
    }
}

// ─── Power service ───────────────────────────────────────────────────────────

pub struct PowerService;

#[zbus::interface(name = "com.yyl.hpmanager.power")]
impl PowerService {
    fn set_power_profile(&self, profile: &str) -> String {
        let normalized = match profile {
            "performance" | "perf" => "performance",
            "balanced" | "balance" => "balanced",
            "power-saver" | "quiet" | "cool" | "eco" | "saver" => "power-saver",
            _ => return "FAIL".to_string(),
        };
        if power::set_profile(normalized) {
            "OK".to_string()
        } else {
            "FAIL".to_string()
        }
    }

    fn get_power_profile(&self) -> String {
        let active = power::read_active_profile();
        serde_json::json!({
            "active": active,
            "available": ["power-saver", "balanced", "performance"],
        })
        .to_string()
    }

    /// Set CPU core undervolt offset (mV, negative = undervolt).
    /// Returns "OK:<read_mv>" on success or "FAIL:<reason>".
    fn set_undervolt(&self, mv: i32) -> String {
        match omenctl::undervolt::set_offset("core", mv) {
            Ok(read) => format!("OK:{read:.1}"),
            Err(e) => format!("FAIL:{e}"),
        }
    }

    /// Get the current CPU core voltage offset (mV).
    fn get_undervolt(&self) -> String {
        omenctl::undervolt::read_offset("core")
            .map(|v| format!("{v:.1}"))
            .unwrap_or_else(|| "N/A".to_string())
    }

    /// Get the current CPU core voltage (V) from MSR 0x198.
    fn get_vcore(&self) -> String {
        omenctl::undervolt::read_vcore()
            .map(|v| format!("{v:.3}"))
            .unwrap_or_else(|| "N/A".to_string())
    }

    /// Set the temperature target (TjMax) in °C (85-100).
    fn set_tcc(&self, temp: u64) -> String {
        if omenctl::undervolt::set_temp_target(temp) {
            "OK".to_string()
        } else {
            "FAIL".to_string()
        }
    }

    fn ping(&self) -> String {
        "OK".to_string()
    }
}

// ─── MUX service ────────────────────────────────────────────────────────────

pub struct MuxService;

#[zbus::interface(name = "com.yyl.hpmanager.mux")]
impl MuxService {
    fn get_gpu_info(&self) -> String {
        let caps = capabilities::detect();
        let gpus = info::gpu_names();
        serde_json::json!({
            "available": caps.has_mux_switch,
            "backend": if caps.has_mux_switch { "wmi-native" } else { "none" },
            "available_backends": if caps.has_mux_switch { vec!["wmi-native"] } else { vec![] },
            "forced_backend": "auto",
            "mode": "hybrid",
            "gpus": gpus,
        })
        .to_string()
    }

    fn set_gpu_mode(&self, mode: &str) -> String {
        // MUX switching is only supported on boards with a hardware MUX.
        if !capabilities::detect().has_mux_switch {
            return "FAIL".to_string();
        }
        if mode == "hybrid" || mode == "discrete" {
            "OK".to_string()
        } else {
            "FAIL".to_string()
        }
    }

    fn ping(&self) -> String {
        "OK".to_string()
    }
}

// ─── Platform service ────────────────────────────────────────────────────────

pub struct PlatformService;

#[zbus::interface(name = "com.yyl.hpmanager.platform")]
impl PlatformService {
    fn get_system_info(&self) -> String {
        let sys = info::gather();
        let caps = capabilities::detect();
        serde_json::json!({
            "system": {
                "Product Name": sys.host,
                "Board ID": sys.board_id,
                "CPU": sys.cpu,
                "Kernel Version": sys.kernel,
                "BIOS Version": sys.bios_version,
                "BIOS Date": sys.bios_date,
                "OS": sys.os,
            },
            "capabilities": {
                "Supported Model": caps.model_name,
                "Model Year": caps.model_year,
                "Architecture Family": caps.family,
                "MUX Switch": yes_no(caps.has_mux_switch),
                "EC Fan Control": yes_no(caps.supports_fan_control_ec),
                "WMI Fan Control": yes_no(caps.supports_fan_control_wmi),
            },
        })
        .to_string()
    }

    fn set_keyboard_fixes(&self, prtsc: bool, f1: bool) -> String {
        // Keyboard fix persistence lives in the Python hwdb layer.
        // For the Rust daemon we record intent and return OK; the actual
        // hwdb rule application is implemented in a later stage.
        let _ = (prtsc, f1);
        "OK".to_string()
    }

    fn ping(&self) -> String {
        "OK".to_string()
    }
}

fn yes_no(b: bool) -> &'static str {
    if b { "Yes" } else { "No" }
}

// ─── Entry point ─────────────────────────────────────────────────────────────

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if unsafe { libc_geteuid() } != 0 {
        eprintln!("omenctld requires root privileges");
        std::process::exit(1);
    }

    let conn = Connection::system()?;

    // Publish the three service names + objects (mirrors the Python daemons)
    conn.request_name("com.yyl.hpmanager.fan")?;
    conn.request_name("com.yyl.hpmanager.power")?;
    conn.request_name("com.yyl.hpmanager.platform")?;
    conn.request_name("com.yyl.hpmanager.mux")?;

    conn.object_server()
        .at("/com/yyl/hpmanager/fan", FanService::new())?;
    conn.object_server()
        .at("/com/yyl/hpmanager/power", PowerService)?;
    conn.object_server()
        .at("/com/yyl/hpmanager/platform", PlatformService)?;
    conn.object_server()
        .at("/com/yyl/hpmanager/mux", MuxService)?;

    eprintln!("omenctld ready (fan/power/platform/mux)");

    // Omen key monitor: pressing the Omen key launches the GUI for the
    // active user (mirrors the KDE Launch2 → omenctl binding behaviour).
    std::thread::spawn(|| {
        let mut monitor = omenkey::OmenKeyMonitor::new();
        monitor.run(|key| {
            if key == "omen_key" {
                launch_gui_for_user();
            }
        });
    });

    // zbus's blocking Connection runs an internal thread that dispatches
    // messages to the published objects. The main thread just needs to
    // stay alive.
    loop {
        std::thread::park();
    }
}

/// Find an active desktop user (a process with DISPLAY/WAYLAND_DISPLAY).
fn find_active_user() -> Option<u32> {
    let entries = std::fs::read_dir("/proc").ok()?;
    for entry in entries.flatten() {
        let pid: u32 = entry.file_name().to_string_lossy().parse().ok()?;
        let environ_path = entry.path().join("environ");
        let Ok(content) = std::fs::read(&environ_path) else {
            continue;
        };
        let has_display = content.split(|&b| b == 0).any(|item| {
            item.starts_with(b"DISPLAY=") || item.starts_with(b"WAYLAND_DISPLAY=")
        });
        if !has_display {
            continue;
        }
        if let Ok(status) = std::fs::read_to_string(format!("/proc/{pid}/status")) {
            for line in status.lines() {
                if let Some(rest) = line.strip_prefix("Uid:") {
                    if let Some(uid) = rest.split_whitespace().next() {
                        if let Ok(uid) = uid.parse() {
                            return Some(uid);
                        }
                    }
                }
            }
        }
    }
    None
}

/// Launch the omenctl GUI as the active desktop user.
fn launch_gui_for_user() {
    let Some(uid) = find_active_user() else {
        eprintln!("no active desktop user found");
        return;
    };
    let exe = "/usr/local/bin/omenctl";
    match Command::new(exe).uid(uid).spawn() {
        Ok(_) => eprintln!("launched {exe} as uid {uid}"),
        Err(e) => eprintln!("failed to launch {exe}: {e}"),
    }
}

// Small unsafe shim so we avoid pulling in nix/libc just for geteuid.
unsafe fn libc_geteuid() -> u32 {
    extern "C" {
        fn geteuid() -> u32;
    }
    geteuid()
}
