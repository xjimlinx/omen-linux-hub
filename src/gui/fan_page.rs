//! Fan page — fan mode control, live RPM/temps, and system info.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use gtk::prelude::*;
use gtk::{Align, Button, Label, Orientation};

use crate::{dbus, fan, hwmon, info};

pub fn build() -> gtk::Widget {
    let root = gtk::Box::new(Orientation::Vertical, 20);
    root.set_margin_top(28);
    root.set_margin_bottom(28);
    root.set_margin_start(36);
    root.set_margin_end(36);

    let title = Label::new(Some("风扇控制"));
    title.add_css_class("title-1");
    title.set_xalign(0.0);
    root.append(&title);

    // Live status
    let status = Label::new(Some(&fan_status_text()));
    status.set_xalign(0.0);
    status.set_halign(Align::Start);
    status.add_css_class("card");
    root.append(&status);

    // Fan mode buttons
    let mode_title = Label::new(Some("风扇模式"));
    mode_title.add_css_class("title-4");
    mode_title.set_xalign(0.0);
    root.append(&mode_title);

    let mode_buttons: Rc<RefCell<Vec<Button>>> = Rc::new(RefCell::new(Vec::new()));
    let mode_box = gtk::Box::new(Orientation::Horizontal, 12);
    mode_box.set_halign(Align::Start);
    for (mode, label) in [("auto", "自动"), ("max", "最大"), ("custom", "自定义")] {
        let btn = Button::with_label(label);
        let buttons = mode_buttons.clone();
        let mode = mode.to_string();
        btn.connect_clicked(move |_| {
            super::set_fan(&mode);
            let idx = fan_mode_index(&mode);
            let borrowed = buttons.borrow();
            super::highlight_only(&borrowed, idx);
        });
        mode_buttons.borrow_mut().push(btn.clone());
        mode_box.append(&btn);
    }
    root.append(&mode_box);

    // System information
    root.append(&gtk::Separator::new(Orientation::Horizontal));

    let sys_title = Label::new(Some("系统信息"));
    sys_title.add_css_class("title-4");
    sys_title.set_xalign(0.0);
    root.append(&sys_title);

    let sys = info::gather();
    let sys_label = Label::new(Some(&format!(
        "系统：{}\n内核：{}\nCPU：{}\nGPU：{}\nBIOS：{} ({})",
        sys.os, sys.kernel, sys.cpu, sys.gpu, sys.bios_version, sys.bios_date
    )));
    sys_label.set_xalign(0.0);
    sys_label.set_halign(Align::Start);
    sys_label.add_css_class("card");
    root.append(&sys_label);

    // Periodic refresh
    let status_clone = status.clone();
    let mode_buttons_refresh = mode_buttons.clone();
    glib::timeout_add_local(Duration::from_secs(1), move || {
        status_clone.set_text(&fan_status_text());
        let current = current_fan_mode();
        let borrowed = mode_buttons_refresh.borrow();
        super::highlight_only(&borrowed, fan_mode_index(&current));
        glib::ControlFlow::Continue
    });

    root.upcast()
}

fn fan_mode_index(mode: &str) -> usize {
    match mode {
        "max" => 1,
        "custom" | "performance" => 2,
        _ => 0,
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

fn fan_status_text() -> String {
    let sensors = hwmon::discover_sensors();
    let cpu_temp = hwmon::cpu_temperature(&sensors)
        .map(|t| format!("{t:.1}°C"))
        .unwrap_or_else(|| "N/A".to_string());
    let gpu_temp = hwmon::gpu_temperature(&sensors)
        .map(|t| format!("{t:.1}°C"))
        .unwrap_or_else(|| "N/A".to_string());

    if let Some(json) = dbus::fan_get_info() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json) {
            let mode = v["mode"].as_str().unwrap_or("auto");
            let mut rpms = Vec::new();
            if let Some(fans) = v["fans"].as_object() {
                for (k, f) in fans {
                    rpms.push(format!("风扇{k}: {} RPM", f["current"].as_i64().unwrap_or(0)));
                }
            }
            return format!(
                "当前模式：{mode}\nCPU 温度：{cpu_temp}\nGPU 温度：{gpu_temp}\n{}",
                if rpms.is_empty() { "风扇转速：N/A".to_string() } else { rpms.join("\n") }
            );
        }
    }

    if let Some(path) = fan::find_hwmon_path() {
        let mode = fan::read_mode(&path);
        let n = fan::fan_count(&path);
        let rpms: Vec<String> = (1..=n)
            .map(|i| format!("风扇{i}: {} RPM", fan::read_rpm(&path, i)))
            .collect();
        return format!(
            "当前模式：{mode}\nCPU 温度：{cpu_temp}\nGPU 温度：{gpu_temp}\n{}",
            rpms.join("\n")
        );
    }

    format!("风扇：N/A\nCPU 温度：{cpu_temp}\nGPU 温度：{gpu_temp}")
}
