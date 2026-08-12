//! Dashboard page — live status cards + quick actions.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use gtk::prelude::*;
use gtk::{Align, Button, Label, Orientation};

use crate::{capabilities, dbus, fan, hwmon, info, power};

pub fn build() -> gtk::Widget {
    let root = gtk::Box::new(Orientation::Vertical, 20);
    root.set_margin_top(28);
    root.set_margin_bottom(28);
    root.set_margin_start(36);
    root.set_margin_end(36);

    let title = Label::new(Some("仪表盘"));
    title.add_css_class("title-1");
    title.set_xalign(0.0);
    root.append(&title);

    // Gauges: ring = usage %, center = usage number (ring color),
    // below = temperature/secondary text.
    let gauge_row = gtk::Box::new(Orientation::Horizontal, 24);
    gauge_row.set_halign(Align::Center);
    let cpu_gauge = super::circular_gauge::build("CPU", (0.31, 0.78, 0.95));
    let gpu_gauge = super::circular_gauge::build("GPU", (1.0, 0.30, 0.30));
    let mem_gauge = super::circular_gauge::build("内存", (0.18, 0.76, 0.49));
    gauge_row.append(&cpu_gauge.widget);
    gauge_row.append(&gpu_gauge.widget);
    gauge_row.append(&mem_gauge.widget);
    root.append(&gauge_row);

    // Live status (refreshed every second)
    let status = Label::new(Some(&status_text()));
    status.set_xalign(0.0);
    status.set_halign(Align::Start);
    status.add_css_class("card");
    root.append(&status);

    // ── Fan quick actions ──
    let fan_title = Label::new(Some("风扇模式"));
    fan_title.add_css_class("title-4");
    fan_title.set_xalign(0.0);
    root.append(&fan_title);

    let fan_buttons: Rc<RefCell<Vec<Button>>> = Rc::new(RefCell::new(Vec::new()));
    let fan_box = gtk::Box::new(Orientation::Horizontal, 12);
    fan_box.set_halign(Align::Start);
    for (mode, label) in [("auto", "自动"), ("max", "最大"), ("custom", "自定义")] {
        let btn = Button::with_label(label);
        let buttons = fan_buttons.clone();
        let mode = mode.to_string();
        btn.connect_clicked(move |_| {
            super::set_fan(&mode);
            let idx = fan_mode_index(&mode);
            let borrowed = buttons.borrow();
            super::highlight_only(&borrowed, idx);
        });
        fan_buttons.borrow_mut().push(btn.clone());
        fan_box.append(&btn);
    }
    root.append(&fan_box);

    // ── Power quick actions ──
    let power_title = Label::new(Some("电源模式"));
    power_title.add_css_class("title-4");
    power_title.set_xalign(0.0);
    root.append(&power_title);

    let power_buttons: Rc<RefCell<Vec<Button>>> = Rc::new(RefCell::new(Vec::new()));
    let power_box = gtk::Box::new(Orientation::Horizontal, 12);
    power_box.set_halign(Align::Start);
    for (profile, label) in [
        ("power-saver", "节能"),
        ("balanced", "平衡"),
        ("performance", "性能"),
    ] {
        let btn = Button::with_label(label);
        let buttons = power_buttons.clone();
        let profile = profile.to_string();
        btn.connect_clicked(move |_| {
            super::set_power(&profile);
            let idx = power_profile_index(&profile);
            let borrowed = buttons.borrow();
            super::highlight_only(&borrowed, idx);
        });
        power_buttons.borrow_mut().push(btn.clone());
        power_box.append(&btn);
    }
    root.append(&power_box);

    // Board info
    let caps = capabilities::detect();
    let board = Label::new(Some(&format!(
        "机型：{} ({}) — 家族：{}",
        caps.model_name, caps.product_id, caps.family
    )));
    board.set_xalign(0.0);
    board.add_css_class("dim-label");
    root.append(&board);

    // Periodic refresh: update status text, gauges AND button highlights
    let status_clone = status.clone();
    let fan_buttons_refresh = fan_buttons.clone();
    let power_buttons_refresh = power_buttons.clone();
    let cpu_gauge_refresh = cpu_gauge.clone();
    let gpu_gauge_refresh = gpu_gauge.clone();
    let mem_gauge_refresh = mem_gauge.clone();
    glib::timeout_add_local(Duration::from_secs(1), move || {
        status_clone.set_text(&status_text());
        // Update gauges: center = usage, below = temperature
        let sensors = hwmon::discover_sensors();
        let cpu_sub = hwmon::cpu_temperature(&sensors)
            .map(|t| format!("CPU {t:.0}°C"))
            .unwrap_or_else(|| "CPU N/A".to_string());
        let gpu_sub = hwmon::gpu_temperature(&sensors)
            .map(|t| format!("GPU {t:.0}°C"))
            .unwrap_or_else(|| "GPU N/A".to_string());
        let cpu_usage = info::cpu_usage();
        super::circular_gauge::set_usage(&cpu_gauge_refresh, cpu_usage, &cpu_sub);
        if let Some(u) = hwmon::gpu_usage() {
            super::circular_gauge::set_usage(&gpu_gauge_refresh, u, &gpu_sub);
        }
        let mem = info::memory_info();
        let mem_sub = format!("内存 {:.1} GB", mem.used_kb as f64 / 1024.0 / 1024.0);
        super::circular_gauge::set_usage(&mem_gauge_refresh, mem.used_percent, &mem_sub);
        // Sync fan button highlight to current mode
        let current_fan = current_fan_mode();
        let fb = fan_buttons_refresh.borrow();
        super::highlight_only(&fb, fan_mode_index(&current_fan));
        // Sync power button highlight
        let current_power = current_power_profile();
        let pb = power_buttons_refresh.borrow();
        super::highlight_only(&pb, power_profile_index(&current_power));
        glib::ControlFlow::Continue
    });

    root.upcast()
}

fn fan_mode_index(mode: &str) -> usize {
    match mode {
        "max" => 1,
        "custom" | "performance" => 2,
        _ => 0, // auto
    }
}

fn power_profile_index(profile: &str) -> usize {
    match profile {
        "performance" => 2,
        "balanced" => 1,
        _ => 0, // power-saver / quiet / cool
    }
}

fn current_fan_mode() -> String {
    if let Some(json) = dbus::fan_get_info() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json) {
            return v["mode"].as_str().unwrap_or("auto").to_string();
        }
    }
    if let Some(path) = fan::find_hwmon_path() {
        return fan::read_mode(&path);
    }
    "auto".to_string()
}

fn current_power_profile() -> String {
    if let Some(json) = dbus::power_get_profile() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json) {
            return v["active"].as_str().unwrap_or("balanced").to_string();
        }
    }
    power::read_active_profile()
}

fn status_text() -> String {
    let sys = info::gather();
    let sensors = hwmon::discover_sensors();
    let cpu_temp = hwmon::cpu_temperature(&sensors)
        .map(|t| format!("{t:.1}°C"))
        .unwrap_or_else(|| "N/A".to_string());
    let gpu_temp = hwmon::gpu_temperature(&sensors)
        .map(|t| format!("{t:.1}°C"))
        .unwrap_or_else(|| "N/A".to_string());

    let fan_line = if let Some(json) = dbus::fan_get_info() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json) {
            let mode = v["mode"].as_str().unwrap_or("auto");
            let mut rpms = Vec::new();
            if let Some(fans) = v["fans"].as_object() {
                for (k, f) in fans {
                    rpms.push(format!("风扇{k}: {} RPM", f["current"].as_i64().unwrap_or(0)));
                }
            }
            format!("风扇模式：{mode}{}", if rpms.is_empty() { String::new() } else { format!("（{}）", rpms.join("，")) })
        } else {
            "风扇：N/A".to_string()
        }
    } else if let Some(path) = fan::find_hwmon_path() {
        let mode = fan::read_mode(&path);
        let n = fan::fan_count(&path);
        let rpms: Vec<String> = (1..=n)
            .map(|i| format!("风扇{i}: {} RPM", fan::read_rpm(&path, i)))
            .collect();
        format!("风扇模式：{mode}（{}）", rpms.join("，"))
    } else {
        "风扇：N/A".to_string()
    };

    let power_line = if let Some(json) = dbus::power_get_profile() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json) {
            format!("电源模式：{}", power::display_name(v["active"].as_str().unwrap_or("balanced")))
        } else {
            "电源：N/A".to_string()
        }
    } else {
        format!("电源模式：{}", power::display_name(&power::read_active_profile()))
    };

    let mem = info::memory_info();
    let mem_line = format!(
        "内存使用率：{:.0}% ({:.1} GB / {:.1} GB)",
        mem.used_percent,
        mem.used_kb as f64 / 1024.0 / 1024.0,
        mem.total_kb as f64 / 1024.0 / 1024.0,
    );

    let cpu_usage = info::cpu_usage();
    let gpu_usage = hwmon::gpu_usage()
        .map(|u| format!("{u:.0}%"))
        .unwrap_or_else(|| "N/A".to_string());

    format!(
        "系统：{}\n内核：{}\nCPU：{}\nGPU：{}\n\nCPU 温度：{}  ·  CPU 使用率：{:.0}%\nGPU 温度：{}  ·  GPU 使用率：{}\n\n{}\n{}\n{}",
        sys.os, sys.kernel, sys.cpu, sys.gpu, cpu_temp, cpu_usage, gpu_temp, gpu_usage, fan_line, power_line, mem_line
    )
}
