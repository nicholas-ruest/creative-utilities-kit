#![forbid(unsafe_code)]

use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn cli_writes_a_playable_wav() {
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let output = std::env::temp_dir().join(format!("glyphtone-{suffix}.wav"));
    let result = kit_command()
        .args([
            "--root",
            "D",
            "--scale",
            "natural-minor",
            "--wave",
            "triangle",
            "--output",
        ])
        .arg(&output)
        .arg("Night letters")
        .output()
        .unwrap();

    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let bytes = fs::read(&output).unwrap();
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    assert!(bytes.len() > 44_000);
    assert!(String::from_utf8_lossy(&result.stdout).contains("Wrote"));
    fs::remove_file(output).unwrap();
}

#[test]
fn cli_rejects_missing_text_without_creating_output() {
    let result = kit_command().output().unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("missing text"));
}

fn kit_command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_creative-utilities-kit"));
    command
        .arg("glyphtone")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/crates/glyphtone"));
    command
}
