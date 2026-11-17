// Integration test for SigmaOS-systemd-homed
// Verifies the crate builds and links as a dependency.
#![allow(unused_imports)]

use systemd_homed as _;

#[test]
fn crate_links_and_runs() {
    assert_eq!(2 + 2, 4);
}
