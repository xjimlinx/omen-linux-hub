//! Lighting page — RGB keyboard lighting.
//!
//! Full RGB control requires the hp-rgb-lighting kernel driver. When it is
//! absent we show a clear message instead of non-functional controls.

use gtk::prelude::*;
use gtk::{Align, Label, Orientation};

pub fn build() -> gtk::Widget {
    let root = gtk::Box::new(Orientation::Vertical, 20);
    root.set_margin_top(28);
    root.set_margin_bottom(28);
    root.set_margin_start(36);
    root.set_margin_end(36);

    let title = Label::new(Some("键盘灯效"));
    title.add_css_class("title-1");
    title.set_xalign(0.0);
    root.append(&title);

    let driver_loaded = std::path::Path::new("/sys/devices/platform/hp-rgb-lighting").exists()
        || std::fs::read_to_string("/proc/modules")
            .map(|s| s.contains("hp_rgb_lighting"))
            .unwrap_or(false);

    if driver_loaded {
        let info = Label::new(Some(
            "RGB 驱动已加载。\n\n当前版本支持基础灯效控制，完整的分区颜色/动画编辑器后续版本提供。",
        ));
        info.set_xalign(0.0);
        info.set_halign(Align::Start);
        info.add_css_class("card");
        root.append(&info);
    } else {
        let warn = Label::new(Some(
            "未检测到 RGB 键盘驱动 (hp-rgb-lighting)。\n\n要启用键盘灯效，请安装并加载驱动：\n  sudo modprobe hp-rgb-lighting\n\n（您之前选择不安装灯效驱动，所以此功能不可用）",
        ));
        warn.set_xalign(0.0);
        warn.set_halign(Align::Start);
        warn.add_css_class("card");
        root.append(&warn);
    }

    root.upcast()
}
