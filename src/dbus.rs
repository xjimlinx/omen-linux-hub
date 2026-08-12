//! D-Bus client helpers for talking to the omenctld daemon.
//!
//! Each helper returns `None` when the daemon is unavailable, so callers
//! can fall back to direct sysfs access (CLI) or show an error (GUI).

use zbus::blocking::{Connection, Proxy};

fn call_string(service: &str, path: &str, iface: &str, method: &str, arg: &str) -> Option<String> {
    let conn = Connection::system().ok()?;
    let p = Proxy::new(&conn, service, path, iface).ok()?;
    p.call(method, &(arg,)).ok()
}

fn call_no_arg(service: &str, path: &str, iface: &str, method: &str) -> Option<String> {
    let conn = Connection::system().ok()?;
    let p = Proxy::new(&conn, service, path, iface).ok()?;
    p.call(method, &()).ok()
}

/// Set fan mode via the daemon. Returns the daemon's "OK"/"FAIL" response.
pub fn fan_set_mode(mode: &str) -> Option<String> {
    call_string(
        "com.yyl.hpmanager.fan",
        "/com/yyl/hpmanager/fan",
        "com.yyl.hpmanager.fan",
        "SetFanMode",
        mode,
    )
}

/// Get current fan mode from the daemon.
pub fn fan_get_mode() -> Option<String> {
    call_no_arg(
        "com.yyl.hpmanager.fan",
        "/com/yyl/hpmanager/fan",
        "com.yyl.hpmanager.fan",
        "GetFanMode",
    )
}

/// Get fan info JSON from the daemon.
pub fn fan_get_info() -> Option<String> {
    call_no_arg(
        "com.yyl.hpmanager.fan",
        "/com/yyl/hpmanager/fan",
        "com.yyl.hpmanager.fan",
        "GetFanInfo",
    )
}

/// Set power profile via the daemon.
pub fn power_set_profile(profile: &str) -> Option<String> {
    call_string(
        "com.yyl.hpmanager.power",
        "/com/yyl/hpmanager/power",
        "com.yyl.hpmanager.power",
        "SetPowerProfile",
        profile,
    )
}

/// Get power profile JSON from the daemon.
pub fn power_get_profile() -> Option<String> {
    call_no_arg(
        "com.yyl.hpmanager.power",
        "/com/yyl/hpmanager/power",
        "com.yyl.hpmanager.power",
        "GetPowerProfile",
    )
}

/// Get system info JSON from the daemon.
pub fn platform_get_system_info() -> Option<String> {
    call_no_arg(
        "com.yyl.hpmanager.platform",
        "/com/yyl/hpmanager/platform",
        "com.yyl.hpmanager.platform",
        "GetSystemInfo",
    )
}

/// True if the daemon is reachable on the system bus.
pub fn daemon_available() -> bool {
    Connection::system().is_ok()
}

/// Set CPU core undervolt offset (mV) via the daemon. Returns "OK:<mv>" or "FAIL:<reason>".
pub fn undervolt_set(mv: i32) -> Option<String> {
    let conn = Connection::system().ok()?;
    let p = Proxy::new(
        &conn,
        "com.yyl.hpmanager.power",
        "/com/yyl/hpmanager/power",
        "com.yyl.hpmanager.power",
    )
    .ok()?;
    p.call("SetUndervolt", &(mv,)).ok()
}

/// Get the current CPU core voltage offset (mV) via the daemon.
pub fn undervolt_get() -> Option<String> {
    let conn = Connection::system().ok()?;
    let p = Proxy::new(
        &conn,
        "com.yyl.hpmanager.power",
        "/com/yyl/hpmanager/power",
        "com.yyl.hpmanager.power",
    )
    .ok()?;
    p.call("GetUndervolt", &()).ok()
}

/// Set the temperature target (TjMax) via the daemon.
pub fn tcc_set(temp: u64) -> Option<String> {
    let conn = Connection::system().ok()?;
    let p = Proxy::new(
        &conn,
        "com.yyl.hpmanager.power",
        "/com/yyl/hpmanager/power",
        "com.yyl.hpmanager.power",
    )
    .ok()?;
    p.call("SetTcc", &(temp,)).ok()
}
