//! omenctl — HP OMEN laptop control tool for Linux (Rust rewrite).
//!
//! Core CLI covering system info, fan control, power profiles and
//! temperature monitoring. Logic mirrors the Python OmenCtl project.

use clap::{Parser, Subcommand};

use omenctl::{capabilities, dbus, fan, gui, hwmon, info, power};

#[derive(Parser)]
#[command(name = "omenctl", version, about = "HP OMEN laptop control tool for Linux")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Show OMEN system info (default)
    Info,

    /// Fan control
    Fan {
        /// Fan mode: max, auto, custom
        mode: String,
    },

    /// Power profile
    Power {
        /// Profile: performance, balanced, power-saver (quiet/cool)
        profile: String,
    },

    /// Show temperatures
    Temp,

    /// Generate hardware report
    Dump,
}

fn main() {
    let cli = Cli::parse();

    // No subcommand → launch the GUI (mirrors Python omenctl behaviour)
    let Some(command) = cli.command else {
        gui::run();
        return;
    };
    match command {
        Commands::Info => cmd_info(),
        Commands::Fan { mode } => cmd_fan(&mode),
        Commands::Power { profile } => cmd_power(&profile),
        Commands::Temp => cmd_temp(),
        Commands::Dump => cmd_dump(),
    }
}

fn print_banner() {
    let host = info::gather();
    println!("\x1b[91m   ____                        ______ __\x1b[0m");
    println!("\x1b[91m  / __ \\____ ___  ___  ____   / ____// /_/ /\x1b[0m");
    println!("\x1b[91m / / / / __ `__ \\/ _ \\/ __ \\ / /    / __/ /\x1b[0m");
    println!("\x1b[91m/ /_/ / / / / / /  __/ / / // /___ / /_ / /\x1b[0m");
    println!("\x1b[91m\\____/_/ /_/ /_/\\___/_/ /_/ \\____/\\__//_/\x1b[0m");
    println!();
    println!("  \x1b[36mOS:\x1b[0m     {}", host.os);
    println!("  \x1b[36mKernel:\x1b[0m {}", host.kernel);
    println!("  \x1b[36mCPU:\x1b[0m    {}", host.cpu);
    println!("  \x1b[36mGPU:\x1b[0m    {}", host.gpu);
}

fn cmd_info() {
    print_banner();
    println!();

    let caps = capabilities::detect();
    let sensors = hwmon::discover_sensors();

    // Fan mode + RPM
    if let Some(hwmon_path) = fan::find_hwmon_path() {
        let mode = fan::read_mode(&hwmon_path);
        let n = fan::fan_count(&hwmon_path);
        let rpms: Vec<String> = (1..=n)
            .map(|i| format!("{} RPM", fan::read_rpm(&hwmon_path, i)))
            .collect();
        println!("  \x1b[36mFan Mode:\x1b[0m      {}", mode);
        if !rpms.is_empty() {
            println!("  \x1b[36mFan RPM:\x1b[0m       {}", rpms.join(", "));
        }
    } else {
        println!("  \x1b[36mFan Mode:\x1b[0m      unknown (no hp-wmi hwmon)");
    }

    // Power profile
    let profile = power::read_active_profile();
    println!("  \x1b[36mPower Profile:\x1b[0m  {}", power::display_name(&profile));

    // Temperatures
    if let Some(t) = hwmon::cpu_temperature(&sensors) {
        println!("  \x1b[36mCPU Temp:\x1b[0m      {t:.1}°C");
    }
    if let Some(t) = hwmon::gpu_temperature(&sensors) {
        println!("  \x1b[36mGPU Temp:\x1b[0m      {t:.1}°C");
    }

    println!();
    println!("  \x1b[36mBoard:\x1b[0m         {} ({})", caps.product_id, caps.model_name);
    println!("  \x1b[36mFamily:\x1b[0m        {} ({})", caps.family, caps.model_year);
}

fn cmd_fan(mode: &str) {
    let normalized = match mode {
        "max" => "max",
        "auto" => "auto",
        "custom" | "performance" => "custom",
        _ => {
            eprintln!("Invalid fan mode '{mode}'. Use: max, auto, custom");
            std::process::exit(1);
        }
    };

    // Prefer the D-Bus daemon (root) when available
    if let Some(resp) = dbus::fan_set_mode(normalized) {
        if resp == "OK" {
            println!("Fan mode set to '{normalized}': OK");
            return;
        }
        eprintln!("Fan mode set to '{normalized}': {resp}");
        std::process::exit(1);
    }

    // Fallback: direct sysfs write (requires root)
    match fan::find_hwmon_path() {
        Some(hwmon_path) => {
            if fan::set_mode(&hwmon_path, normalized) {
                println!("Fan mode set to '{normalized}': OK");
            } else {
                eprintln!("Fan mode set to '{normalized}': FAILED");
                eprintln!("  hint: install/run omenctld, or use sudo omenctl fan {normalized}");
                std::process::exit(1);
            }
        }
        None => {
            eprintln!("No hp-wmi hwmon interface found — fan control unavailable");
            std::process::exit(1);
        }
    }
}

fn cmd_power(profile: &str) {
    let normalized = match profile {
        "performance" | "perf" => "performance",
        "balanced" | "balance" => "balanced",
        "power-saver" | "quiet" | "cool" | "eco" | "saver" => "power-saver",
        _ => {
            eprintln!("Invalid profile '{profile}'. Use: performance, balanced, power-saver");
            std::process::exit(1);
        }
    };

    // Prefer the D-Bus daemon (root) when available
    if let Some(resp) = dbus::power_set_profile(normalized) {
        if resp == "OK" {
            println!("Power profile set to '{}': OK", power::display_name(normalized));
            return;
        }
        eprintln!("Power profile set to '{}': {resp}", normalized);
        std::process::exit(1);
    }

    if power::set_profile(normalized) {
        println!("Power profile set to '{}': OK", power::display_name(normalized));
    } else {
        eprintln!("Power profile set to '{}': FAILED", normalized);
        eprintln!("  hint: install/run omenctld, or use sudo omenctl power {normalized}");
        std::process::exit(1);
    }
}

fn cmd_temp() {
    let sensors = hwmon::discover_sensors();
    match hwmon::cpu_temperature(&sensors) {
        Some(t) => println!("CPU: {t:.1}°C"),
        None => println!("CPU: N/A"),
    }
    match hwmon::gpu_temperature(&sensors) {
        Some(t) => println!("GPU: {t:.1}°C"),
        None => println!("GPU: N/A"),
    }
}

fn cmd_dump() {
    print_banner();
    println!();

    let caps = capabilities::detect();
    println!("  \x1b[36mBoard ID:\x1b[0m        {}", caps.product_id);
    println!("  \x1b[36mModel:\x1b[0m           {}", caps.model_name);
    println!("  \x1b[36mFamily:\x1b[0m          {} ({})", caps.family, caps.model_year);
    println!("  \x1b[36mMUX Switch:\x1b[0m      {}", yes_no(caps.has_mux_switch));
    println!("  \x1b[36mEC Fan Control:\x1b[0m  {}", yes_no(caps.supports_fan_control_ec));
    println!("  \x1b[36mWMI Fan Control:\x1b[0m {}", yes_no(caps.supports_fan_control_wmi));
    println!("  \x1b[36mGPU Boost:\x1b[0m       {}", yes_no(caps.supports_gpu_power_boost));
    println!("  \x1b[36mUndervolt:\x1b[0m       {}", yes_no(caps.supports_undervolt));
    println!("  \x1b[36m4-Zone RGB:\x1b[0m      {}", yes_no(caps.has_four_zone_rgb));
    println!("  \x1b[36mPer-Key RGB:\x1b[0m     {}", yes_no(caps.has_per_key_rgb));

    if !caps.notes.is_empty() {
        println!();
        println!("  \x1b[33mNotes:\x1b[0m {}", caps.notes);
    }
}

fn yes_no(b: bool) -> &'static str {
    if b { "Yes" } else { "No" }
}
