//! Circular usage gauge drawn with cairo.
//!
//! Layout: the ring arc shows the usage percentage, the **center** shows the
//! usage number (colored to match the ring), and the **label below** shows
//! the temperature (or any other secondary text).

use std::cell::Cell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{Align, Box as GtkBox, DrawingArea, Label, Orientation, Overlay};

#[derive(Clone)]
pub struct Gauge {
    pub widget: gtk::Widget,
    center_label: Label,
    title_label: Label,
    drawing: DrawingArea,
    color: (u8, u8, u8),
    usage: Rc<Cell<f64>>,
}

/// Build a gauge with a fixed ring color. `title` is the static name shown
/// under the ring (e.g. "CPU").
pub fn build(title: &str, color: (f64, f64, f64)) -> Gauge {
    let (ring_r, ring_g, ring_b) = (
        (color.0 * 255.0) as u8,
        (color.1 * 255.0) as u8,
        (color.2 * 255.0) as u8,
    );

    let container = GtkBox::new(Orientation::Vertical, 6);
    container.set_halign(Align::Center);
    container.set_valign(Align::Center);

    let drawing = DrawingArea::new();
    drawing.set_content_width(170);
    drawing.set_content_height(170);

    // Center label: usage %, colored to match the ring
    let center_label = Label::new(None);
    center_label.add_css_class("title-4");
    center_label.set_halign(Align::Center);

    // Title label below: temperature / secondary text
    let title_label = Label::new(Some(title));
    title_label.add_css_class("dim-label");
    title_label.set_halign(Align::Center);

    let usage = Rc::new(Cell::new(0.0_f64));
    let usage_ref = usage.clone();
    drawing.set_draw_func(move |_, ctx, w, h| {
        let value = usage_ref.get();
        let frac: f64 = (value / 100.0).clamp(0.0_f64, 1.0_f64);
        let ring_color = (
            ring_r as f64 / 255.0,
            ring_g as f64 / 255.0,
            ring_b as f64 / 255.0,
        );
        draw_ring(ctx, w as f64, h as f64, frac, ring_color);
    });

    // Overlay: ring + centered usage number INSIDE the ring
    let overlay = Overlay::new();
    overlay.set_child(Some(&drawing));
    overlay.add_overlay(&center_label);

    container.append(&overlay);
    container.append(&title_label);

    Gauge {
        widget: container.upcast(),
        center_label,
        title_label,
        drawing,
        color: (ring_r, ring_g, ring_b),
        usage,
    }
}

/// Update the gauge: `usage` drives the ring + center number, `subtitle`
/// is shown below (e.g. the temperature).
pub fn set_usage(gauge: &Gauge, usage: f64, subtitle: &str) {
    gauge.usage.set(usage);
    let (r, g, b) = gauge.color;
    // Pango markup uses #RRGGBB hex, not CSS rgb() function syntax
    let hex = format!("#{r:02x}{g:02x}{b:02x}");
    gauge.center_label.set_markup(&format!(
        "<span foreground='{hex}' font_weight='900' size='22000'>{usage:.0}%</span>"
    ));
    gauge.title_label.set_text(subtitle);
    gauge.drawing.queue_draw();
}

fn draw_ring(
    cr: &gtk::cairo::Context,
    w: f64,
    h: f64,
    frac: f64,
    color: (f64, f64, f64),
) {
    let (cx, cy) = (w / 2.0, h / 2.0);
    let radius = (w.min(h) / 2.0) - 14.0;
    let line_width = 13.0;

    // Background ring (always visible, soft white)
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.14);
    cr.set_line_width(line_width);
    cr.set_line_cap(gtk::cairo::LineCap::Round);
    cr.arc(cx, cy, radius, 0.0, 2.0 * std::f64::consts::PI);
    cr.stroke().ok();

    // Progress arc (usage)
    if frac > 0.0 {
        let (r, g, b) = color;
        cr.set_source_rgb(r, g, b);
        let start = -std::f64::consts::FRAC_PI_2;
        let sweep = frac * 2.0 * std::f64::consts::PI;
        cr.arc(cx, cy, radius, start, start + sweep);
        cr.stroke().ok();
    }

    // Inner thin ring for depth
    cr.set_line_width(1.5);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.35);
    cr.arc(cx, cy, radius - 11.0, 0.0, 2.0 * std::f64::consts::PI);
    cr.stroke().ok();
}
