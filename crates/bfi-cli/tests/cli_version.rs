//! The command answers its version, so a downloaded package can be told from
//! another.

use std::io;
use std::process::Command;

#[test]
fn cli_version_is_answered() -> io::Result<()> {
    let ended = Command::new(env!("CARGO_BIN_EXE_bamboozle"))
        .arg("--version")
        .output()?;

    let said = String::from_utf8_lossy(&ended.stdout);
    let expected = format!("bamboozle {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(
        said, expected,
        "the name and the version this package was built as"
    );
    assert!(ended.status.success(), "asking the version is no error");
    Ok(())
}
