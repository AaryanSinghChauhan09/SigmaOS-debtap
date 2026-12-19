// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_detects_cycles_orphans_and_rdeps() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-debtap");
    let path = std::env::temp_dir().join(format!(
        "sigmaos-debtap-it-{}-{}.graph",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let cyc_path = path.with_extension("cycle");
    std::fs::write(&path, "app: libfoo\nlibfoo: libc\nlibc:\n").unwrap();
    std::fs::write(&cyc_path, "a: b\nb: a\n").unwrap();

    // Act
    let no_cyc = Command::new(bin)
        .args(["cycles", path.to_str().unwrap()])
        .output()
        .expect("no cycles");
    let has_cyc = Command::new(bin)
        .args(["cycles", cyc_path.to_str().unwrap()])
        .output()
        .expect("has cycles");
    let orphans = Command::new(bin)
        .args(["orphans", path.to_str().unwrap()])
        .output()
        .expect("orphans");
    let rdeps = Command::new(bin)
        .args(["rdeps", path.to_str().unwrap(), "libfoo"])
        .output()
        .expect("rdeps");

    // Assert
    assert!(no_cyc.status.success());
    assert!(!has_cyc.status.success(), "cycle should exit nonzero");
    assert!(String::from_utf8_lossy(&has_cyc.stdout).contains("a -> b -> a"));
    assert_eq!(String::from_utf8_lossy(&orphans.stdout).trim(), "app");
    assert_eq!(String::from_utf8_lossy(&rdeps.stdout).trim(), "app");
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(&cyc_path);
}
