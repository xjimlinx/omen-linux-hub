//! omenctl — HP OMEN laptop control tool for Linux (Rust rewrite).
//!
//! Shared library used by both the CLI (`omenctl`) and the daemon
//! (`omenctld`). Core hardware access is split into focused modules:
//! sysfs helpers, hwmon temperature sensors, fan control, power
//! profiles, model capabilities and system information.

pub mod capabilities;
pub mod dbus;
pub mod fan;
pub mod gui;
pub mod hwmon;
pub mod info;
pub mod omenkey;
pub mod power;
pub mod sysfs;
pub mod undervolt;
