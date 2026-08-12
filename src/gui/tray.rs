//! System tray icon (StatusNotifierItem) via the pure-Rust `ksni` crate.
//!
//! Runs on a dedicated thread (ksni's synchronous dbus loop), independent
//! of the GTK main loop, so it stays alive while the window is open/hidden.

use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem, ToolTip, Tray};

use crate::{dbus, fan, hwmon};

pub struct OmenTray;

impl Tray for OmenTray {
    fn id(&self) -> String {
        "com.omenctl.tray".to_string()
    }

    fn title(&self) -> String {
        "Omen Linux Hub".to_string()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![omen_icon()]
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            icon_name: "omenctl".to_string(),
            icon_pixmap: vec![omen_icon()],
            title: "Omen Linux Hub".to_string(),
            description: status_text(),
        }
    }

    /// Left-click on the tray icon restores the window.
    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = std::process::Command::new("omenctl").spawn();
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: "打开 Omen Linux Hub".to_string(),
                activate: Box::new(|_tray: &mut Self| {
                    let _ = std::process::Command::new("omenctl").spawn();
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "退出".to_string(),
                activate: Box::new(|_tray: &mut Self| {
                    // Kill only the GUI process (not omenctld), then quit tray
                    let _ = std::process::Command::new("pkill")
                        .args(["-x", "omenctl"])
                        .spawn();
                    std::process::exit(0);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

/// Spawn the tray on a dedicated thread (ksni's synchronous dbus loop).
pub fn spawn() {
    let service = ksni::TrayService::new(OmenTray);
    service.spawn();
}

/// Compose a short status line for the tray tooltip.
fn status_text() -> String {
    let sensors = hwmon::discover_sensors();
    let cpu = hwmon::cpu_temperature(&sensors)
        .map(|t| format!("{t:.0}°C"))
        .unwrap_or_else(|| "N/A".to_string());
    let gpu = hwmon::gpu_temperature(&sensors)
        .map(|t| format!("{t:.0}°C"))
        .unwrap_or_else(|| "N/A".to_string());

    let fan_line = if let Some(json) = dbus::fan_get_info() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json) {
            let mode = v["mode"].as_str().unwrap_or("auto");
            let mut rpms = Vec::new();
            if let Some(fans) = v["fans"].as_object() {
                for (k, f) in fans {
                    rpms.push(format!("{k}:{}RPM", f["current"].as_i64().unwrap_or(0)));
                }
            }
            format!("风扇 {mode} {}", rpms.join(" "))
        } else {
            "风扇 N/A".to_string()
        }
    } else if let Some(path) = fan::find_hwmon_path() {
        let mode = fan::read_mode(&path);
        let n = fan::fan_count(&path);
        let rpms: Vec<String> = (1..=n).map(|i| fan::read_rpm(&path, i).to_string()).collect();
        format!("风扇 {mode} {}", rpms.join(" "))
    } else {
        "风扇 N/A".to_string()
    };

    format!("CPU {cpu} · GPU {gpu} · {fan_line}")
}

/// Build the Omen diamond logo: a magenta→red gradient rhombus
/// (#ff2c74 → #ff0b1d, matching the brand accent) on a transparent
/// background (ARGB32, network byte order).
fn omen_icon() -> Icon {
    let size = 48i32;
    let mut data = vec![0u8; (size * size * 4) as usize]; // fully transparent
    let cx = (size - 1) as f64 / 2.0;
    let cy = cx;
    let radius = cx - 3.0;

    for y in 0..size {
        for x in 0..size {
            // Rhombus test: Manhattan distance to center <= radius
            let d = (x as f64 - cx).abs() + (y as f64 - cy).abs();
            if d <= radius {
                // Diagonal magenta→red gradient
                let t = (x as f64 + y as f64) / (2.0 * (size - 1) as f64);
                let r = 255u8;
                let g = (44.0 - 33.0 * t) as u8; // 44 → 11
                let b = (116.0 - 87.0 * t) as u8; // 116 → 29
                let idx = ((y * size + x) * 4) as usize;
                data[idx] = 255; // A
                data[idx + 1] = r; // R
                data[idx + 2] = g; // G
                data[idx + 3] = b; // B
            }
        }
    }
    Icon {
        width: size,
        height: size,
        data,
    }
}
