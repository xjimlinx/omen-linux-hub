//! Keyboard page — PrtSc/F1 fixes and macro command bindings.

use std::path::PathBuf;

use gtk::prelude::*;
use gtk::{Align, Button, Entry, Label, Orientation, Switch};

pub fn build() -> gtk::Widget {
    let root = gtk::Box::new(Orientation::Vertical, 20);
    root.set_margin_top(28);
    root.set_margin_bottom(28);
    root.set_margin_start(36);
    root.set_margin_end(36);

    let title = Label::new(Some("键盘"));
    title.add_css_class("title-1");
    title.set_xalign(0.0);
    root.append(&title);

    // ── Keyboard fixes ──
    let fix_card = gtk::Box::new(Orientation::Vertical, 12);
    fix_card.add_css_class("card");
    fix_card.set_margin_top(8);
    fix_card.set_margin_bottom(8);

    let fix_header = Label::new(Some("按键修复"));
    fix_header.add_css_class("title-4");
    fix_header.set_xalign(0.0);
    fix_card.append(&fix_header);

    let (prtsc_sw, prtsc_row) = switch_row("修复截屏键 (PrtSc)", "使 PrtSc 键作为真正的 Print Screen 工作");
    fix_card.append(&prtsc_row);

    let (f1_sw, f1_row) = switch_row("修复 F1 键", "使 F1 键作为标准 F1 工作");
    fix_card.append(&f1_row);

    let apply_btn = Button::with_label("应用更改");
    apply_btn.add_css_class("suggested-action");
    apply_btn.set_halign(Align::Start);
    let prtsc_clone = prtsc_sw.clone();
    let f1_clone = f1_sw.clone();
    apply_btn.connect_clicked(move |_| {
        apply_fixes(prtsc_clone.is_active(), f1_clone.is_active());
    });
    fix_card.append(&apply_btn);

    root.append(&fix_card);

    // ── Macros ──
    let macro_card = gtk::Box::new(Orientation::Vertical, 12);
    macro_card.add_css_class("card");

    let macro_header = Label::new(Some("宏与命令"));
    macro_header.add_css_class("title-4");
    macro_header.set_xalign(0.0);
    macro_card.append(&macro_header);

    let macro_desc = Label::new(Some("给 Omen 键 / 计算器键分配终端命令"));
    macro_desc.add_css_class("dim-label");
    macro_desc.set_xalign(0.0);
    macro_card.append(&macro_desc);

    let mut entries: Vec<(String, Entry)> = Vec::new();
    for (id, name) in [("omen_key", "Omen 键"), ("calculator", "计算器键")] {
        let row = gtk::Box::new(Orientation::Horizontal, 12);
        let lbl = Label::new(Some(name));
        lbl.set_width_request(120);
        lbl.set_xalign(0.0);
        row.append(&lbl);

        let entry = Entry::new();
        entry.set_placeholder_text(Some("终端命令..."));
        entry.set_hexpand(true);
        if let Some(saved) = load_macro(id) {
            entry.set_text(&saved);
        }
        row.append(&entry);

        entries.push((id.to_string(), entry));
        macro_card.append(&row);
    }

    let save_btn = Button::with_label("保存宏");
    save_btn.set_halign(Align::Start);
    let entries_clone = entries.clone();
    save_btn.connect_clicked(move |_| save_macros(&entries_clone));
    macro_card.append(&save_btn);

    root.append(&macro_card);

    root.upcast()
}

fn switch_row(title: &str, desc: &str) -> (Switch, gtk::Box) {
    let row = gtk::Box::new(Orientation::Horizontal, 16);
    let info = gtk::Box::new(Orientation::Vertical, 4);
    info.set_hexpand(true);
    let t = Label::new(Some(title));
    t.set_xalign(0.0);
    t.add_css_class("title-4");
    info.append(&t);
    let d = Label::new(Some(desc));
    d.set_xalign(0.0);
    d.add_css_class("dim-label");
    d.set_wrap(true);
    info.append(&d);
    row.append(&info);

    let sw = Switch::new();
    sw.set_valign(gtk::Align::Center);
    row.append(&sw);
    (sw, row)
}

fn macros_path() -> PathBuf {
    std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config"))
        .join("hp-manager")
        .join("macros.json")
}

fn load_macro(id: &str) -> Option<String> {
    let path = macros_path();
    let content = std::fs::read_to_string(path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&content).ok()?;
    v.get(id)?.as_str().map(|s| s.to_string())
}

fn save_macros(entries: &[(String, Entry)]) {
    let mut map = serde_json::Map::new();
    for (id, entry) in entries {
        let text = entry.text().to_string();
        if !text.trim().is_empty() {
            map.insert(id.clone(), serde_json::Value::String(text));
        }
    }
    let path = macros_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&serde_json::Value::Object(map)) {
        let _ = std::fs::write(path, json);
    }
    eprintln!("macros saved");
}

fn apply_fixes(prtsc: bool, f1: bool) {
    // Persist the hwdb fixes via the daemon's SetKeyboardFixes method.
    if let Some(resp) = crate::dbus::platform_get_system_info() {
        let _ = resp;
    }
    // Call SetKeyboardFixes through a dedicated proxy.
    use zbus::blocking::{Connection, Proxy};
    if let Ok(conn) = Connection::system() {
        if let Ok(p) = Proxy::new(
            &conn,
            "com.yyl.hpmanager.platform",
            "/com/yyl/hpmanager/platform",
            "com.yyl.hpmanager.platform",
        ) {
            let _: Option<String> = p.call("SetKeyboardFixes", &(prtsc, f1)).ok();
        }
    }
    eprintln!("keyboard fixes: prtsc={prtsc}, f1={f1}");
}
