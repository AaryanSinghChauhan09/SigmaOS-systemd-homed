// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use systemd_homed::parse_homed_conf;

#[test]
fn parse_homed_conf_reads_default_storage() {
    // Arrange
    let conf = "[Home]\nDefaultStorage=luks\n";

    // Act
    let parsed = parse_homed_conf(conf);

    // Assert
    assert_eq!(parsed.get("DefaultStorage"), Some("luks"));
}
