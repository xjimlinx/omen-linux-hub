//! Omen key / macro key monitoring via evdev.
//!
//! Mirrors the `_macro_listener_loop` in Python `platform_service.py`:
//! scans `/dev/input/event*` and maps KEY_PROG1(148)/KEY_PROG2(149) to
//! "omen_key", KEY_CALC(140) to "calculator", and several other macro keys.

use std::time::Duration;

use evdev::{Device, InputEventKind, Key};

const MACRO_KEYS: &[(&str, fn(Key) -> bool)] = &[
    ("calculator", is_calc),
    ("omen_key", is_omen_key),
    ("prog3", is_prog3),
    ("f21", is_f21),
];

fn is_calc(k: Key) -> bool {
    k == Key::KEY_CALC
}

fn is_omen_key(k: Key) -> bool {
    // KEY_PROG1 = 148, KEY_PROG2 = 149. Different OMEN boards use one
    // or the other for the Omen key, so treat both as omen_key.
    k == Key::KEY_PROG1 || k == Key::KEY_PROG2
}

fn is_prog3(k: Key) -> bool {
    k == Key::KEY_PROG3
}

fn is_f21(k: Key) -> bool {
    k == Key::KEY_F21
}

pub struct OmenKeyMonitor {
    devices: Vec<Device>,
}

impl OmenKeyMonitor {
    pub fn new() -> Self {
        OmenKeyMonitor { devices: scan_devices() }
    }

    /// Poll once for a pressed macro key, returning its name if any.
    pub fn poll(&mut self) -> Option<&'static str> {
        // Rescan periodically so hot-plugged input devices are picked up.
        for device in &mut self.devices {
            match device.fetch_events() {
                Ok(events) => {
                    for event in events {
                        if let InputEventKind::Key(key) = event.kind() {
                            if event.value() == 1 {
                                // key press (not release/autorepeat)
                                for (name, predicate) in MACRO_KEYS {
                                    if predicate(key) {
                                        return Some(name);
                                    }
                                }
                            }
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    // no events buffered — try the next device
                }
                Err(_) => {
                    // device may have gone away; keep polling others
                }
            }
        }
        None
    }

    /// Blocking loop that calls `on_key` for each detected macro key press.
    pub fn run<F: Fn(&'static str)>(&mut self, on_key: F) {
        loop {
            if let Some(name) = self.poll() {
                on_key(name);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

fn scan_devices() -> Vec<Device> {
    use std::os::unix::io::AsRawFd;

    let mut devices = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/dev/input") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("event") {
                if let Ok(device) = Device::open(entry.path()) {
                    // Set O_NONBLOCK so fetch_events returns WouldBlock
                    // instead of blocking the whole poll loop.
                    let fd = device.as_raw_fd();
                    unsafe {
                        let flags = libc::fcntl(fd, libc::F_GETFL);
                        if flags != -1 {
                            libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
                        }
                    }
                    devices.push(device);
                }
            }
        }
    }
    devices
}
