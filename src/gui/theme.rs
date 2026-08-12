//! Omen-style dark glass theme (CSS), ported from the Python `_apply_css`.
//!
//! Deep obsidian background, translucent amethyst-glass cards, gradient
//! sidebar, and a red→orange Omen brand accent.

use gtk::gdk;

pub fn apply() {
    let css = r#"
/* ── Window ── */
window {
    background-color: #07080c;
    color: #ffffff;
}

/* ── Sidebar ── */
.sidebar {
    background: linear-gradient(180deg, #0a0b12 0%, #10111a 100%);
}

/* Brand: "Omen" in Omen red, "Linux Hub" in light gray */
.brand-omen {
    font-size: 24px;
    font-weight: 900;
    color: #ff2c74;
}

.brand-hub {
    font-size: 16px;
    font-weight: 700;
    color: #e2e8f0;
}

/* ── Navigation ── */
.nav-button {
    background: transparent;
    border: none;
    border-radius: 12px;
    padding: 12px 16px;
    color: #cbd5e1;
    font-size: 15px;
    font-weight: 500;
    transition: background-color 200ms ease, color 200ms ease, box-shadow 200ms ease;
}

.nav-button:hover {
    background: rgba(255, 255, 255, 0.08);
    color: #ffffff;
    box-shadow: inset 3px 0 0 rgba(255, 44, 116, 0.7);
}

/* ── Cards (translucent glass with top highlight) ── */
.card {
    background: linear-gradient(180deg, rgba(36, 30, 48, 0.78) 0%, rgba(18, 16, 26, 0.72) 100%);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 18px;
    padding: 18px;
    box-shadow: 0 6px 28px rgba(0, 0, 0, 0.4), inset 0 1px 0 rgba(255, 255, 255, 0.06);
}

/* ── Typography ── */
.title-1 {
    font-size: 28px;
    font-weight: 800;
    color: #ffffff;
    letter-spacing: 0.3px;
}

.title-4 {
    font-size: 16px;
    font-weight: 700;
    color: #ffffff;
}

.dim-label {
    color: #94a3b8;
}

/* ── Buttons ── */
button {
    border-radius: 10px;
    padding: 10px 16px;
    font-weight: 600;
    color: #e2e8f0;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.09) 0%, rgba(255, 255, 255, 0.04) 100%);
    border: 1px solid rgba(255, 255, 255, 0.1);
    transition: background-color 200ms ease, border-color 200ms ease, box-shadow 200ms ease;
}

button:hover {
    background: rgba(255, 255, 255, 0.14);
    border-color: rgba(255, 255, 255, 0.2);
    box-shadow: 0 2px 12px rgba(0, 0, 0, 0.3);
}

/* Omen magenta→red accent for the active/primary action */
button.suggested-action {
    background: linear-gradient(135deg, #ff2c74 0%, #ff0b1d 100%);
    color: #ffffff;
    border: none;
    box-shadow: 0 2px 16px rgba(255, 44, 116, 0.35);
}

button.suggested-action:hover {
    box-shadow: 0 4px 24px rgba(255, 11, 29, 0.45);
}

button.destructive-action {
    background: rgba(227, 51, 51, 0.15);
    color: #ff6b6b;
    border: 1px solid rgba(227, 51, 51, 0.25);
}

/* ── Entries ── */
entry {
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 10px;
    padding: 8px 12px;
    color: #ffffff;
}

entry:focus {
    border-color: rgba(255, 47, 116, 0.5);
}

/* ── Separators ── */
separator {
    background: rgba(255, 255, 255, 0.06);
}

/* ── Switches ── */
switch {
    background: rgba(255, 255, 255, 0.1);
    border-radius: 999px;
}

switch:checked {
    background: #ff2c74;
}
"#;

    if let Some(display) = gdk::Display::default() {
        let provider = gtk::CssProvider::new();
        provider.load_from_string(css);
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
