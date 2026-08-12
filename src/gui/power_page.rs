//! Power page — power profile switching + advanced tuning (undervolt, TCC,
//! PL1/PL2 power limits).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use gtk::prelude::*;
use gtk::{Align, Button, Entry, Label, Orientation};

use crate::{capabilities, dbus, power};

pub fn build() -> gtk::Widget {
    let root = gtk::Box::new(Orientation::Vertical, 20);
    root.set_margin_top(28);
    root.set_margin_bottom(28);
    root.set_margin_start(36);
    root.set_margin_end(36);

    let title = Label::new(Some("电源与电压"));
    title.add_css_class("title-1");
    title.set_xalign(0.0);
    root.append(&title);

    // Current profile (refreshed)
    let status = Label::new(Some(&profile_text()));
    status.set_xalign(0.0);
    status.set_halign(Align::Start);
    status.add_css_class("card");
    root.append(&status);

    // Profile buttons (button-group with synced highlight)
    let profile_title = Label::new(Some("性能模式"));
    profile_title.add_css_class("title-4");
    profile_title.set_xalign(0.0);
    root.append(&profile_title);

    let profile_buttons: Rc<RefCell<Vec<Button>>> = Rc::new(RefCell::new(Vec::new()));
    let profiles = gtk::Box::new(Orientation::Horizontal, 12);
    profiles.set_halign(Align::Start);
    for (profile, label) in [
        ("power-saver", "节能"),
        ("balanced", "平衡"),
        ("performance", "性能"),
    ] {
        let btn = Button::with_label(label);
        let buttons = profile_buttons.clone();
        let profile = profile.to_string();
        btn.connect_clicked(move |_| {
            super::set_power(&profile);
            let idx = power_profile_index(&profile);
            let borrowed = buttons.borrow();
            super::highlight_only(&borrowed, idx);
        });
        profile_buttons.borrow_mut().push(btn.clone());
        profiles.append(&btn);
    }
    root.append(&profiles);

    // Advanced tuning: CPU undervolt + TCC offset
    root.append(&gtk::Separator::new(Orientation::Horizontal));

    let caps = capabilities::detect();
    if caps.supports_undervolt {
        let adv_title = Label::new(Some("高级调优"));
        adv_title.add_css_class("title-4");
        adv_title.set_xalign(0.0);
        root.append(&adv_title);

        let adv_card = gtk::Box::new(Orientation::Vertical, 12);
        adv_card.add_css_class("card");

        // Undervolt row
        let uv_row = gtk::Box::new(Orientation::Horizontal, 12);
        let uv_lbl = Label::new(Some("CPU 降压 (mV)"));
        uv_lbl.set_width_request(140);
        uv_lbl.set_xalign(0.0);
        uv_row.append(&uv_lbl);

        let uv_entry = Entry::new();
        uv_entry.set_placeholder_text(Some("如 -50（负数降压）"));
        if let Some(cur) = dbus::undervolt_get() {
            uv_entry.set_text(&cur);
        }
        uv_entry.set_hexpand(true);
        uv_row.append(&uv_entry);

        let uv_status = Label::new(None);
        uv_status.set_xalign(0.0);
        uv_status.set_wrap(true);
        let uv_status_refresh = uv_status.clone();
        let uv_apply = Button::with_label("应用降压");
        uv_apply.add_css_class("suggested-action");
        uv_apply.connect_clicked(move |_| {
            let text = uv_entry.text().to_string();
            let mv: i32 = match text.trim().parse() {
                Ok(v) => v,
                Err(_) => {
                    uv_status_refresh.set_markup("<span foreground='#ff4d4d'>✗ 输入无效，请输入整数（如 -50）</span>");
                    return;
                }
            };
            match dbus::undervolt_set(mv) {
                Some(resp) if resp.starts_with("OK") => {
                    let read = resp.strip_prefix("OK:").unwrap_or("");
                    uv_status_refresh.set_markup(&format!(
                        "<span foreground='#2ec27e'>✓ 已应用 {mv}mV，实际读取 {read}mV</span>"
                    ));
                }
                Some(resp) => {
                    let reason = resp.strip_prefix("FAIL:").unwrap_or(&resp);
                    uv_status_refresh.set_markup(&format!(
                        "<span foreground='#ff4d4d'>✗ {reason}</span>"
                    ));
                }
                None => {
                    uv_status_refresh.set_markup("<span foreground='#ff4d4d'>✗ daemon 不可用（omenctld 未运行）</span>");
                }
            }
        });
        uv_row.append(&uv_apply);
        adv_card.append(&uv_row);
        adv_card.append(&uv_status);

        // TCC row
        let tcc_row = gtk::Box::new(Orientation::Horizontal, 12);
        let tcc_lbl = Label::new(Some("温度限制 (°C)"));
        tcc_lbl.set_width_request(140);
        tcc_lbl.set_xalign(0.0);
        tcc_row.append(&tcc_lbl);

        let tcc_entry = Entry::new();
        tcc_entry.set_placeholder_text(Some("如 90（85-100）"));
        tcc_entry.set_hexpand(true);
        tcc_row.append(&tcc_entry);

        let tcc_apply = Button::with_label("应用");
        tcc_apply.connect_clicked(move |_| {
            let text = tcc_entry.text().to_string();
            if let Ok(temp) = text.trim().parse::<u64>() {
                let resp = dbus::tcc_set(temp);
                eprintln!("tcc target {temp}°C -> {:?}", resp);
            }
        });
        tcc_row.append(&tcc_apply);
        adv_card.append(&tcc_row);

        let hint = Label::new(Some(
            "需要 root 权限 + msr 内核模块（sudo modprobe msr）。降压过度可能导致系统不稳定，请谨慎调整。",
        ));
        hint.add_css_class("dim-label");
        hint.set_xalign(0.0);
        hint.set_wrap(true);
        adv_card.append(&hint);

        root.append(&adv_card);
    } else {
        let unsupported = Label::new(Some("此机型不支持 CPU 降压 (Undervolt)"));
        unsupported.set_xalign(0.0);
        unsupported.add_css_class("dim-label");
        root.append(&unsupported);
    }

    // Periodic refresh
    let status_clone = status.clone();
    let profile_buttons_refresh = profile_buttons.clone();
    glib::timeout_add_local(Duration::from_secs(1), move || {
        status_clone.set_text(&profile_text());
        let current = current_power_profile();
        let borrowed = profile_buttons_refresh.borrow();
        super::highlight_only(&borrowed, power_profile_index(&current));
        glib::ControlFlow::Continue
    });

    root.upcast()
}

fn power_profile_index(profile: &str) -> usize {
    match profile {
        "performance" => 2,
        "balanced" => 1,
        _ => 0, // power-saver / quiet / cool
    }
}

fn current_power_profile() -> String {
    if let Some(json) = dbus::power_get_profile() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json) {
            return v["active"].as_str().unwrap_or("balanced").to_string();
        }
    }
    power::read_active_profile()
}

fn profile_text() -> String {
    if let Some(json) = dbus::power_get_profile() {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json) {
            let active = v["active"].as_str().unwrap_or("balanced");
            return format!("当前模式：{}", power::display_name(active));
        }
    }
    format!(
        "当前模式：{}",
        power::display_name(&power::read_active_profile())
    )
}


