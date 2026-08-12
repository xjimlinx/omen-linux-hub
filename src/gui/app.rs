//! Main window: floating sidebar navigation + content stack.

use gtk::glib;
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Button, Label, Orientation, Stack, StackTransitionType};

use super::{app_profiles, dashboard, fan_page, keyboard_page, lighting_page, mux_page, power_page, settings_page};

pub fn build_ui(app: &Application) -> ApplicationWindow {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Omen Linux Hub")
        .default_width(1080)
        .default_height(720)
        .build();

    // Closing the window hides it to the tray instead of quitting.
    window.connect_close_request(|win| {
        win.set_visible(false);
        glib::Propagation::Stop
    });

    let hbox = gtk::Box::new(Orientation::Horizontal, 0);

    // ── Sidebar (flush to the left edge, no outer margin) ──
    let sidebar = gtk::Box::new(Orientation::Vertical, 4);
    sidebar.set_width_request(240);
    sidebar.add_css_class("sidebar");
    sidebar.set_margin_top(16);
    sidebar.set_margin_bottom(16);
    sidebar.set_margin_start(0);
    sidebar.set_margin_end(16);

    // Brand row (logo icon + name)
    let brand_row = gtk::Box::new(Orientation::Horizontal, 10);
    brand_row.set_margin_bottom(20);
    brand_row.set_margin_start(10);
    let logo = gtk::Image::from_icon_name("computer-symbolic");
    logo.set_pixel_size(28);
    brand_row.append(&logo);
    let brand_box = gtk::Box::new(Orientation::Horizontal, 6);
    brand_box.set_valign(gtk::Align::Center);
    let omen_lbl = Label::new(Some("Omen"));
    omen_lbl.add_css_class("brand-omen");
    brand_box.append(&omen_lbl);
    let hub_lbl = Label::new(Some("Linux Hub"));
    hub_lbl.add_css_class("brand-hub");
    brand_box.append(&hub_lbl);
    brand_row.append(&brand_box);
    sidebar.append(&brand_row);

    sidebar.append(&gtk::Separator::new(Orientation::Horizontal));

    // ── Content stack ──
    let stack = Stack::new();
    stack.set_transition_type(StackTransitionType::SlideLeftRight);
    stack.set_transition_duration(220);

    // (id, title, icon, widget)
    let pages: Vec<(&str, &str, &str, gtk::Widget)> = vec![
        ("dashboard", "仪表盘", "view-grid-symbolic", dashboard::build()),
        ("fan", "风扇", "system-run-symbolic", fan_page::build()),
        ("power", "电源与电压", "battery-symbolic", power_page::build()),
        ("lighting", "灯效", "preferences-color-symbolic", lighting_page::build()),
        ("keyboard", "键盘", "input-keyboard-symbolic", keyboard_page::build()),
        ("mux", "MUX 显卡切换", "video-display-symbolic", mux_page::build()),
        ("app_profiles", "应用配置", "applications-system-symbolic", app_profiles::build()),
        ("settings", "设置", "preferences-system-symbolic", settings_page::build()),
    ];

    for (id, title, icon, widget) in &pages {
        stack.add_named(widget, Some(id));

        // Nav button: icon + label
        let btn = Button::new();
        btn.add_css_class("nav-button");
        btn.set_halign(gtk::Align::Fill);

        let row = gtk::Box::new(Orientation::Horizontal, 12);
        let ic = gtk::Image::from_icon_name(icon);
        ic.set_pixel_size(18);
        row.append(&ic);
        let lbl = Label::new(Some(title));
        lbl.set_xalign(0.0);
        row.append(&lbl);
        btn.set_child(Some(&row));

        let stack_ref = stack.clone();
        let id = id.to_string();
        btn.connect_clicked(move |_| {
            stack_ref.set_visible_child_name(&id);
        });
        sidebar.append(&btn);
    }

    hbox.append(&sidebar);

    // Content
    hbox.append(&stack);

    window.set_child(Some(&hbox));
    window.present();

    // Default page
    stack.set_visible_child_name("dashboard");

    // System tray icon (runs on its own thread)
    super::tray::spawn();

    window
}
