#![forbid(unsafe_code)]
//! SigmaOS-systemd-homed — homectl-style CLI.
//!
//! Commands:
//!   config                 show homed.conf settings
//!   list                   list portable home records
//!   show <name>            show one record
//!   state <name>           record state only
//!
//! Env: SIGMAOS_HOMED_CONF, SIGMAOS_HOMED_HOME_DIR.

use std::process::ExitCode;

use systemd_homed::{find_record, list_records, load_config, state_label};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-systemd-homed: {msg}");
    ExitCode::from(1)
}

fn usage() -> ExitCode {
    eprintln!("usage: sigmaos-systemd-homed <config|list|show|state> ...");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        return usage();
    };
    match cmd.as_str() {
        "config" => match load_config() {
            Ok(c) => {
                for (k, v) in &c.settings {
                    println!("{k}={v}");
                }
                if c.settings.is_empty() {
                    println!("(no homed.conf or empty [Homed] section)");
                }
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        "list" => match list_records() {
            Ok(v) => {
                if v.is_empty() {
                    println!("no portable home records");
                }
                for r in v {
                    println!(
                        "{:<16} uid={:<6} gid={:<6} state={} disk={}",
                        r.user_name,
                        r.uid.map(|u| u.to_string()).unwrap_or_else(|| "?".into()),
                        r.gid.map(|u| u.to_string()).unwrap_or_else(|| "?".into()),
                        state_label(&r.state),
                        r.disk_size
                            .map(|d| format!("{d}B"))
                            .unwrap_or_else(|| "?".into())
                    );
                }
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        "show" => {
            let Some(n) = args.get(1) else { return usage() };
            match find_record(n) {
                Ok(Some(r)) => {
                    println!("userName: {}", r.user_name);
                    println!("userRealName: {}", r.user_real_name);
                    println!("userRecordName: {}", r.user_record_name);
                    println!("uid: {:?}", r.uid);
                    println!("gid: {:?}", r.gid);
                    println!("state: {}", state_label(&r.state));
                    println!("diskSize: {:?}", r.disk_size);
                    ExitCode::SUCCESS
                }
                Ok(None) => fail(format!("no record for {n}")),
                Err(e) => fail(e),
            }
        }
        "state" => {
            let Some(n) = args.get(1) else { return usage() };
            match find_record(n) {
                Ok(Some(r)) => {
                    println!("{}", state_label(&r.state));
                    ExitCode::SUCCESS
                }
                Ok(None) => fail(format!("no record for {n}")),
                Err(e) => fail(e),
            }
        }
        _ => usage(),
    }
}
