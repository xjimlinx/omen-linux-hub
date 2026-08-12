//! Model capability database, mirroring `common/capabilities.py`.
//!
//! Maps HP OMEN/Victus board IDs to hardware support profiles.

use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct ModelCapabilities {
    pub product_id: String,
    pub model_name: String,
    pub model_year: u32,
    pub family: String,
    pub supports_fan_control_wmi: bool,
    pub supports_fan_control_ec: bool,
    pub supports_fan_curves: bool,
    pub fan_zone_count: u32,
    pub has_mux_switch: bool,
    pub supports_gpu_power_boost: bool,
    pub has_four_zone_rgb: bool,
    pub has_per_key_rgb: bool,
    pub supports_undervolt: bool,
    pub supports_tcc_offset: bool,
    pub supports_power_limits: bool,
    pub notes: String,
}

/// Compact constructor with sensible defaults (mirrors ModelCapabilities kwargs).
fn cap(
    id: &str,
    name: &str,
    year: u32,
    family: &str,
) -> ModelCapabilities {
    ModelCapabilities {
        product_id: id.to_string(),
        model_name: name.to_string(),
        model_year: year,
        family: family.to_string(),
        supports_fan_control_wmi: true,
        supports_fan_control_ec: true,
        supports_fan_curves: true,
        fan_zone_count: 2,
        has_mux_switch: false,
        supports_gpu_power_boost: true,
        has_four_zone_rgb: true,
        has_per_key_rgb: false,
        supports_undervolt: true,
        supports_tcc_offset: true,
        supports_power_limits: true,
        notes: String::new(),
    }
}

impl ModelCapabilities {
    fn with(mut self, f: impl FnOnce(&mut Self)) -> Self {
        f(&mut self);
        self
    }
}

/// Known model database (board_id -> capabilities).
fn known_models() -> Vec<ModelCapabilities> {
    vec![
        // OMEN 15 Series (2020-2021)
        cap("8A14", "OMEN 15 (2020) Intel", 2020, "OMEN"),
        cap("878C", "OMEN Laptop 15-ek0xxx", 2020, "OMEN")
            .with(|c| c.notes = "Direct EC fan control highly recommended when hp-wmi fails".into()),
        cap("878A", "OMEN 15 (2020) AMD", 2020, "OMEN"),

        // OMEN 16 Series
        cap("8A43", "OMEN by HP Gaming Laptop 16-n0xxx", 2022, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),
        cap("8BAB", "OMEN by HP Gaming Laptop 16-wf0xxx", 2023, "OMEN")
            .with(|c| {
                c.has_mux_switch = true;
                c.supports_fan_control_ec = false;
                c.notes = "Uses hp-wmi / hwmon routes; direct legacy EC writes are unsafe".into();
            }),
        cap("8BAD", "OMEN 16 (2023) Intel", 2023, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),
        cap("8CD1", "OMEN 16 (2023) AMD", 2023, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),
        cap("8C58", "OMEN 16 Transcend", 2024, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),
        cap("8D24", "OMEN 16 (2024)", 2024, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),
        cap("8D26", "OMEN 16 (2024) AMD", 2024, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),
        cap("8BCD", "OMEN by HP Gaming Laptop 16-xd0xxx", 2023, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),
        cap("8E35", "OMEN MAX 16t-ah000", 2025, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.has_per_key_rgb = true; }),
        cap("8E41", "OMEN MAX 16-ah0xxx", 2025, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; c.has_per_key_rgb = true; }),
        cap("8D88", "OMEN MAX Gaming Laptop 16-ak0xxx", 2025, "OMEN")
            .with(|c| {
                c.has_mux_switch = true;
                c.supports_fan_control_ec = false;
                c.has_per_key_rgb = true;
            }),
        cap("8C77", "OMEN by HP Gaming Laptop 16-wf1xxx", 2024, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),
        cap("8C78", "OMEN by HP Gaming Laptop 16-wf1xxx", 2024, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),

        // OMEN 17 Series
        cap("8BB1", "OMEN 17 / Victus 15", 2023, "OMEN/Victus")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),

        // Victus Series
        cap("88EC", "Victus by HP 16-e0xxx", 2021, "Victus"),
        cap("8934", "Victus by HP 16-e0xxx", 2021, "Victus"),
        cap("8A25", "Victus by HP 15-fb0xxx", 2022, "Victus"),
        cap("8A97", "Victus by HP 16-d1xxx", 2022, "Victus"),
        cap("8B19", "Victus by HP 16-r0xxx", 2023, "Victus")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),
        cap("8B1A", "Victus by HP 16-s0xxx", 2023, "Victus")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),
        cap("8BBE", "Victus by HP 16-r0xxx", 2023, "Victus")
            .with(|c| { c.has_mux_switch = true; }),
        cap("88F8", "Victus by HP Laptop 16-d0xxx", 2023, "Victus")
            .with(|c| { c.notes = "s2idle only — S3 sleep not available".into(); }),
        cap("8C9C", "Victus by HP Gaming Laptop 16-s1xxx", 2024, "Victus")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_ec = false; }),

        // Legacy models migrated from OmenCore
        cap("8A15", "OMEN 15 (2020) AMD", 2020, "Legacy")
            .with(|c| { c.supports_undervolt = false; }),
        cap("8574", "OMEN 15-dc1xxx (2019) Intel", 2019, "Legacy")
            .with(|c| { c.supports_fan_control_wmi = false; c.has_four_zone_rgb = false; }),
        cap("8600", "OMEN 15-dh0xxx (2019) Intel", 2019, "Legacy")
            .with(|c| { c.has_four_zone_rgb = false; }),
        cap("8787", "OMEN 15-en0038ur (2020) AMD", 2020, "Legacy")
            .with(|c| { c.has_mux_switch = true; c.supports_undervolt = false; }),
        cap("88D2", "OMEN by HP Laptop 15z-en100 (2021) AMD", 2021, "Legacy")
            .with(|c| { c.supports_undervolt = false; }),
        cap("8BAF", "OMEN 16 (2021) Intel", 2021, "OMEN")
            .with(|c| { c.has_mux_switch = true; }),
        cap("8BB0", "OMEN 16 (2021) AMD", 2021, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_undervolt = false; }),
        cap("8CD0", "OMEN 16 (2022) Intel", 2022, "OMEN")
            .with(|c| { c.has_mux_switch = true; }),
        cap("8A44", "OMEN 16 (2022) n0xxx AMD", 2022, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_undervolt = false; }),
        cap("8BCA", "OMEN 16 (2023) wf0xxx Intel", 2023, "OMEN")
            .with(|c| { c.has_mux_switch = true; }),
        cap("8C76", "OMEN 16 (2024) wf1xxx Intel", 2024, "OMEN")
            .with(|c| { c.has_mux_switch = true; }),
        cap("8B2J", "OMEN 16 (2024) xf0xxx Intel", 2024, "OMEN")
            .with(|c| { c.has_mux_switch = true; }),
        cap("8D2F", "OMEN 16-am0xxx", 2025, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_undervolt = false; }),
        cap("8D40", "OMEN Slim 16 (2025) an0xxx", 2025, "OMEN")
            .with(|c| { c.supports_undervolt = false; c.has_four_zone_rgb = false; }),
        cap("8A18", "OMEN 17-ck1xxx (2022)", 2022, "OMEN")
            .with(|c| { c.has_mux_switch = true; }),
        cap("8C3F", "HP Victus 15-fa1xxx (2022)", 2022, "Victus")
            .with(|c| { c.has_four_zone_rgb = false; c.supports_undervolt = false; }),
        cap("8B9D", "OMEN 17 (2023) Intel", 2023, "OMEN")
            .with(|c| { c.has_mux_switch = true; }),
        cap("17CK2", "OMEN 17-ck2xxx (2023)", 2023, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_wmi = false; }),
        cap("8B9E", "OMEN 17 (2023) AMD", 2023, "OMEN")
            .with(|c| { c.has_mux_switch = true; c.supports_undervolt = false; }),
        cap("8C3A", "OMEN Transcend 14 (2023)", 2023, "Transcend")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_wmi = false; c.has_four_zone_rgb = false; }),
        cap("8C3B", "OMEN Transcend 16 (2023)", 2023, "Transcend")
            .with(|c| { c.has_mux_switch = true; c.supports_fan_control_wmi = false; c.has_four_zone_rgb = false; }),
        cap("88D9", "HP Victus 15 (2022) Intel", 2022, "Victus")
            .with(|c| { c.has_four_zone_rgb = false; }),
        cap("88DA", "HP Victus 15 (2022) AMD", 2022, "Victus")
            .with(|c| { c.has_four_zone_rgb = false; c.supports_undervolt = false; }),
        cap("8A3E", "HP Victus 15 (2022) fb0xxx AMD", 2022, "Victus")
            .with(|c| { c.has_four_zone_rgb = false; c.supports_undervolt = false; }),
        cap("8DCD", "HP Victus 15 (8DCD)", 2024, "Victus")
            .with(|c| { c.has_four_zone_rgb = false; c.supports_undervolt = false; }),
        cap("8A26", "HP Victus 16 (2023/2024) d1xxx", 2023, "Victus")
            .with(|c| { c.supports_undervolt = false; }),
        cap("8BD4", "HP Victus 16-s0xxx AMD", 2023, "Victus")
            .with(|c| { c.supports_undervolt = false; }),
        cap("8C2F", "HP Victus 15/16 (2024+) Ryzen", 2024, "Victus")
            .with(|c| { c.supports_undervolt = false; }),
        cap("88DB", "HP Victus 16 (2022)", 2022, "Victus")
            .with(|c| { c.supports_undervolt = false; }),
        cap("88EE", "HP Victus 16-e0194nw", 2022, "Victus")
            .with(|c| { c.has_four_zone_rgb = false; c.supports_undervolt = false; }),

        // Desktops
        cap("DESKTOP-25L", "OMEN 25L Desktop", 2021, "Desktop")
            .with(|c| { c.supports_fan_control_wmi = false; c.has_four_zone_rgb = false; }),
        cap("DESKTOP-30L", "OMEN 30L Desktop", 2022, "Desktop")
            .with(|c| { c.supports_fan_control_wmi = false; c.has_four_zone_rgb = false; }),
        cap("DESKTOP-35L", "OMEN 35L Desktop", 2023, "Desktop")
            .with(|c| { c.supports_fan_control_wmi = false; c.has_four_zone_rgb = false; }),
        cap("DESKTOP-40L", "OMEN 40L Desktop", 2023, "Desktop")
            .with(|c| { c.supports_fan_control_wmi = false; c.has_four_zone_rgb = false; }),
        cap("DESKTOP-45L", "OMEN 45L Desktop", 2023, "Desktop")
            .with(|c| { c.supports_fan_control_wmi = false; c.has_four_zone_rgb = false; }),
    ]
}

/// Read the board ID from DMI (uppercased, 0x stripped).
pub fn get_board_id() -> String {
    for dmi in [
        "/sys/class/dmi/id/board_name",
        "/sys/devices/virtual/dmi/id/board_name",
    ] {
        if Path::new(dmi).exists() {
            if let Ok(val) = std::fs::read_to_string(dmi) {
                return val.trim().replace("0x", "").to_uppercase();
            }
        }
    }
    "UNKNOWN".to_string()
}

/// Read the product name from DMI.
pub fn get_product_name() -> String {
    for dmi in [
        "/sys/class/dmi/id/product_name",
        "/sys/devices/virtual/dmi/id/product_name",
    ] {
        if Path::new(dmi).exists() {
            if let Ok(val) = std::fs::read_to_string(dmi) {
                return val.trim().to_string();
            }
        }
    }
    "HP Laptop".to_string()
}

/// Detect capabilities for the current board.
pub fn detect() -> ModelCapabilities {
    let board_id = get_board_id();
    let models = known_models();

    // Exact board ID match
    if let Some(c) = models.iter().find(|c| c.product_id == board_id) {
        return c.clone();
    }

    // Product name substring match fallback
    let prod = get_product_name().to_lowercase();
    for c in &models {
        if prod.contains(&c.model_name.to_lowercase()) {
            return c.clone();
        }
    }

    // Default
    cap("DEFAULT", "Unknown HP System", 2023, "HP")
}
