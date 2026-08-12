//! MUX page — GPU info and hybrid/discrete switching.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{Align, Button, Label, Orientation};

use crate::{capabilities, info};

pub fn build() -> gtk::Widget {
    let root = gtk::Box::new(Orientation::Vertical, 20);
    root.set_margin_top(28);
    root.set_margin_bottom(28);
    root.set_margin_start(36);
    root.set_margin_end(36);

    let title = Label::new(Some("MUX 显卡切换"));
    title.add_css_class("title-1");
    title.set_xalign(0.0);
    root.append(&title);

    // GPU info
    let gpus = info::gpu_names();
    let gpu_text = if gpus.is_empty() {
        "未检测到独立显卡".to_string()
    } else {
        gpus.join("\n")
    };
    let gpu_label = Label::new(Some(&format!("显卡：\n{gpu_text}")));
    gpu_label.set_xalign(0.0);
    gpu_label.set_halign(Align::Start);
    gpu_label.add_css_class("card");
    root.append(&gpu_label);

    // Mode switching
    let caps = capabilities::detect();
    let mode_title = Label::new(Some("显卡模式"));
    mode_title.add_css_class("title-4");
    mode_title.set_xalign(0.0);
    root.append(&mode_title);

    if caps.has_mux_switch {
        let mode_buttons: Rc<RefCell<Vec<Button>>> = Rc::new(RefCell::new(Vec::new()));
        let modes = gtk::Box::new(Orientation::Horizontal, 12);
        modes.set_halign(Align::Start);

        for (mode, label) in [("hybrid", "混合模式 (Optimus)"), ("discrete", "独显直连 (Discrete)")] {
            let btn = Button::with_label(label);
            let buttons = mode_buttons.clone();
            let mode = mode.to_string();
            btn.connect_clicked(move |_| {
                set_mux_mode(&mode);
                let idx = if mode == "hybrid" { 0 } else { 1 };
                let borrowed = buttons.borrow();
                super::highlight_only(&borrowed, idx);
            });
            mode_buttons.borrow_mut().push(btn.clone());
            modes.append(&btn);
        }

        root.append(&modes);
        // Highlight hybrid by default
        let borrowed = mode_buttons.borrow();
        super::highlight_only(&borrowed, 0);

        let warn = Label::new(Some("切换显卡模式需要重启系统生效。"));
        warn.add_css_class("dim-label");
        warn.set_xalign(0.0);
        root.append(&warn);
    } else {
        let unsupported = Label::new(Some(
            "此机型（无硬件 MUX）不支持显卡直连切换，当前为混合模式（Optimus）。",
        ));
        unsupported.set_xalign(0.0);
        unsupported.set_halign(Align::Start);
        unsupported.add_css_class("card");
        root.append(&unsupported);
    }

    root.upcast()
}

fn set_mux_mode(mode: &str) {
    use zbus::blocking::{Connection, Proxy};
    if let Ok(conn) = Connection::system() {
        if let Ok(p) = Proxy::new(
            &conn,
            "com.yyl.hpmanager.mux",
            "/com/yyl/hpmanager/mux",
            "com.yyl.hpmanager.mux",
        ) {
            let _: Option<String> = p.call("SetGpuMode", &(mode,)).ok();
        }
    }
    eprintln!("mux mode: {mode}");
}
