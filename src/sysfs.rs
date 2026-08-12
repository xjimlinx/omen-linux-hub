//! Safe sysfs/procfs read/write helpers.
//!
//! Mirrors the Python `common/sysfs.py` semantics:
//! - reads return a default on missing/unparseable files
//! - writes return bool success
//! - paths are validated to stay under `/sys/` or `/proc/`

use std::fs;
use std::path::Path;

const ALLOWED_PREFIXES: [&str; 2] = ["/sys", "/proc"];

fn validate_path(path: &str) -> Result<String, String> {
    // Resolve symlinks (like os.path.realpath) so we can't escape via links.
    let real = fs::canonicalize(path)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| path.to_string());

    if ALLOWED_PREFIXES
        .iter()
        .any(|prefix| real == *prefix || real.starts_with(&format!("{}/", prefix)))
    {
        Ok(real)
    } else {
        Err(format!(
            "Path '{path}' resolves to '{real}', outside allowed prefixes"
        ))
    }
}

/// Read an integer from a sysfs file, returning `default` on failure.
pub fn read_int(path: &str, default: i64) -> i64 {
    match fs::read_to_string(path) {
        Ok(content) => content.trim().parse().unwrap_or(default),
        Err(_) => default,
    }
}

/// Read a string from a sysfs file, returning `default` on failure.
pub fn read_str(path: &str, default: &str) -> String {
    match fs::read_to_string(path) {
        Ok(content) => {
            let trimmed = content.trim().to_string();
            if trimmed.is_empty() {
                default.to_string()
            } else {
                trimmed
            }
        }
        Err(_) => default.to_string(),
    }
}

/// Write a value to a sysfs file, returning true on success.
pub fn write(path: &str, value: impl std::fmt::Display) -> bool {
    if validate_path(path).is_err() {
        return false;
    }
    fs::write(path, value.to_string()).is_ok()
}

/// Check whether a sysfs path exists.
pub fn exists(path: &str) -> bool {
    if validate_path(path).is_err() {
        return false;
    }
    Path::new(path).exists()
}

/// Normalize a platform/thermal profile name for comparison.
pub fn normalize_profile_name(value: &str, default: &str) -> String {
    let raw = if value.trim().is_empty() {
        default
    } else {
        value
    };
    raw.trim().to_lowercase().replace('_', "-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_profile() {
        assert_eq!(normalize_profile_name("Power_Saver", "balanced"), "power-saver");
        assert_eq!(normalize_profile_name("", "balanced"), "balanced");
        assert_eq!(normalize_profile_name("PERFORMANCE", ""), "performance");
    }

    #[test]
    fn test_validate_path_rejects_outside() {
        assert!(validate_path("/etc/passwd").is_err());
    }
}
