use std::process::Command;

const TOOLS: &[&str] = &[
    "caption-fit",
    "loop-stitch",
    "glyphtone",
    "foldmark",
    "palette-guard",
    "daytile",
];

#[test]
fn every_tool_is_discoverable_and_has_nested_help() {
    let root = Command::new(env!("CARGO_BIN_EXE_creative-utilities-kit"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(root.status.success());
    let help = String::from_utf8(root.stdout).unwrap();
    for tool in TOOLS {
        assert!(help.contains(tool));
        let output = Command::new(env!("CARGO_BIN_EXE_creative-utilities-kit"))
            .args([*tool, "--help"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{tool}");
        assert!(
            String::from_utf8_lossy(&output.stdout)
                .contains(&format!("creative-utilities-kit {tool}"))
        );
    }
}

#[test]
fn unknown_tool_is_a_usage_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_creative-utilities-kit"))
        .arg("not-a-tool")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn glyphtone_preserves_literal_text_after_double_dash() {
    let temp = tempfile::tempdir().unwrap();
    let output_path = temp.path().join("literal.wav");
    let output = Command::new(env!("CARGO_BIN_EXE_creative-utilities-kit"))
        .args(["glyphtone", "--sample-rate", "8000", "--output"])
        .arg(&output_path)
        .args(["--", "--help"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(&std::fs::read(output_path).unwrap()[..4], b"RIFF");
}

#[test]
fn glyphtone_preserves_unknown_option_exit_code() {
    let output = Command::new(env!("CARGO_BIN_EXE_creative-utilities-kit"))
        .args(["glyphtone", "--unknown-option"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown option"));
}
