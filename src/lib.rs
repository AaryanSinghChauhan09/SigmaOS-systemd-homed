#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-systemd-homed: systemd-homed configuration + user records.
//!
//! - `homed.conf` INI parser ([Homed] section: DefaultStorage,
//!   DefaultFileSystemType, DefaultImageSize, AutoLogin=, etc.)
//! - Portable home user records (`<name>.identity` JSON-ish files in
//!   /var/lib/systemd/home): userName, userRealName, userRecordName,
//!   uid/gid, state (active/lingering/registered).
//!
//! homectl/homed aren't assumed present — pure parsers with
//! env-overridable paths for fixtures.
//!
//! Env: `SIGMAOS_HOMED_CONF`, `SIGMAOS_HOMED_HOME_DIR`.

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;

fn homed_conf_path() -> PathBuf {
    std::env::var("SIGMAOS_HOMED_CONF")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/etc/systemd/homed.conf"))
}

fn home_dir() -> PathBuf {
    std::env::var("SIGMAOS_HOMED_HOME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/var/lib/systemd/home"))
}

/// homed.conf settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HomedConfig {
    /// [Homed] key=value pairs.
    pub settings: BTreeMap<String, String>,
}

impl HomedConfig {
    /// Get a setting.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.settings.get(key).map(String::as_str)
    }
}

/// Parse homed.conf (INI, `#`/`;` comments).
pub fn parse_homed_conf(text: &str) -> HomedConfig {
    let mut c = HomedConfig::default();
    let mut in_homed = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            let sec = line.trim_matches(|ch| ch == '[' || ch == ']');
            in_homed = sec.eq_ignore_ascii_case("home") || sec.eq_ignore_ascii_case("homed");
            continue;
        }
        if !in_homed || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(eq) = line.find('=') {
            let k = line[..eq].trim().to_string();
            let v = line[eq + 1..].trim().to_string();
            c.settings.insert(k, v);
        }
    }
    c
}

/// Load homed.conf from path (or default location).
pub fn load_config() -> io::Result<HomedConfig> {
    let text = std::fs::read_to_string(homed_conf_path())?;
    Ok(parse_homed_conf(&text))
}

/// Portable home user record (from `*.identity` files).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UserRecord {
    /// userName (login name).
    pub user_name: String,
    /// userRealName (GECOS-style display name).
    pub user_real_name: String,
    /// userRecordName (record identifier).
    pub user_record_name: String,
    /// Numeric uid.
    pub uid: Option<u32>,
    /// Numeric gid.
    pub gid: Option<u32>,
    /// State: registered/active/lingering/offline.
    pub state: String,
    /// Disk size bytes (userDiskSize? actually imageSize).
    pub disk_size: Option<u64>,
    /// Extra unknown fields preserved.
    pub extra: BTreeMap<String, String>,
}

/// Minimal JSON-ish value extractor — homed records are JSON objects.
/// Extracts `"key": "value"` or `"key": number` pairs without a full
/// JSON parser (homed writes flat objects).
pub fn parse_user_record(text: &str) -> UserRecord {
    let mut r = UserRecord::default();
    // find "key" : "value" pairs
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            // read key
            let start = i + 1;
            let mut j = start;
            while j < bytes.len() && bytes[j] != b'"' {
                j += 1;
            }
            if j >= bytes.len() {
                break;
            }
            let key = &text[start..j];
            // skip to colon
            let mut k = j + 1;
            while k < bytes.len()
                && (bytes[k] == b' ' || bytes[k] == b'\t' || bytes[k] == b'\n' || bytes[k] == b'\r')
            {
                k += 1;
            }
            if k >= bytes.len() || bytes[k] != b':' {
                i = j + 1;
                continue;
            }
            k += 1;
            while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                k += 1;
            }
            // read value
            let val = if k < bytes.len() && bytes[k] == b'"' {
                let vs = k + 1;
                let mut ve = vs;
                while ve < bytes.len() && bytes[ve] != b'"' {
                    if bytes[ve] == b'\\' {
                        ve += 1;
                    }
                    ve += 1;
                }
                let v = text[vs..ve.min(bytes.len())]
                    .replace("\\\"", "\"")
                    .replace("\\\\", "\\");
                k = ve + 1;
                v
            } else {
                let vs = k;
                let mut ve = k;
                while ve < bytes.len() && !matches!(bytes[ve], b',' | b'}' | b'\n') {
                    ve += 1;
                }
                k = ve;
                text[vs..ve].trim().trim_matches('"').to_string()
            };
            match key {
                "userName" => r.user_name = val,
                "userRealName" => r.user_real_name = val,
                "userRecordName" => r.user_record_name = val,
                "uid" => r.uid = val.parse().ok(),
                "gid" => r.gid = val.parse().ok(),
                "state" => r.state = val,
                "diskSize" | "userDiskSize" | "imageSize" => r.disk_size = val.parse().ok(),
                _ => {
                    r.extra.insert(key.to_string(), val);
                }
            }
            i = k;
        } else {
            i += 1;
        }
    }
    r
}

/// List all `*.identity` records in the home dir.
pub fn list_records() -> io::Result<Vec<UserRecord>> {
    let dir = home_dir();
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("identity") {
            if let Ok(text) = std::fs::read_to_string(&path) {
                out.push(parse_user_record(&text));
            }
        }
    }
    out.sort_by(|a, b| a.user_name.cmp(&b.user_name));
    Ok(out)
}

/// Find record by userName.
pub fn find_record(name: &str) -> io::Result<Option<UserRecord>> {
    for r in list_records()? {
        if r.user_name == name {
            return Ok(Some(r));
        }
    }
    Ok(None)
}

/// homectl-style status fields: state → human readable.
pub fn state_label(state: &str) -> &'static str {
    match state {
        "registered" => "registered",
        "active" => "active",
        "lingering" => "lingering",
        "offline" => "offline",
        _ => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conf_parse() {
        let text = "# comment\n[Homed]\nDefaultStorage=home\nDefaultFileSystemType=btrfs\nDefaultImageSize=10G\nAutoLogin=no\n[Other]\nX=y\n";
        let c = parse_homed_conf(text);
        assert_eq!(c.get("DefaultStorage"), Some("home"));
        assert_eq!(c.get("AutoLogin"), Some("no"));
        assert_eq!(c.get("X"), None);
    }

    #[test]
    fn record_parse() {
        let text = r#"{
            "userName": "alice",
            "userRealName": "Alice A",
            "userRecordName": "alice",
            "uid": 1001,
            "gid": 1001,
            "state": "active",
            "diskSize": 10737418240
        }"#;
        let r = parse_user_record(text);
        assert_eq!(r.user_name, "alice");
        assert_eq!(r.user_real_name, "Alice A");
        assert_eq!(r.uid, Some(1001));
        assert_eq!(r.state, "active");
        assert_eq!(r.disk_size, Some(10737418240));
    }

    #[test]
    fn record_partial() {
        let text = r#"{"userName":"bob","state":"registered"}"#;
        let r = parse_user_record(text);
        assert_eq!(r.user_name, "bob");
        assert_eq!(r.state, "registered");
        assert!(r.uid.is_none());
    }

    #[test]
    fn fixture_records() {
        let dir = std::env::temp_dir().join(format!("homed-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("alice.identity"),
            r#"{"userName":"alice","uid":1001,"state":"active"}"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("bob.identity"),
            r#"{"userName":"bob","uid":1002,"state":"registered"}"#,
        )
        .unwrap();
        std::env::set_var("SIGMAOS_HOMED_HOME_DIR", &dir);
        let recs = list_records().unwrap();
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[0].user_name, "alice");
        assert_eq!(find_record("bob").unwrap().unwrap().uid, Some(1002));
        std::env::remove_var("SIGMAOS_HOMED_HOME_DIR");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
