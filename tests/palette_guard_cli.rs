use std::fs;
use std::process::Command;

fn binary() -> Command {
    kit_command()
}

#[test]
fn accessible_theme_exits_zero_and_emits_json() {
    let output = binary()
        .args([
            "audit",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/crates/palette-guard/examples/accessible.toml"
            ),
            "--format",
            "json",
        ])
        .output()
        .expect("run palette-guard");
    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("valid JSON");
    assert_eq!(report["passed"], true);
    assert_eq!(report["color_count"], 6);
}

#[test]
fn inaccessible_theme_exits_two() {
    let directory = tempfile::tempdir().expect("temp directory");
    let path = directory.path().join("theme.toml");
    fs::write(
        &path,
        r##"
schema = 1
[colors]
text = "#777777"
background = "#888888"
[[contrast]]
name = "body"
foreground = "text"
background = "background"
"##,
    )
    .expect("write fixture");
    let output = binary()
        .args(["audit", path.to_str().expect("UTF-8 path")])
        .output()
        .expect("run palette-guard");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stdout).contains("result: FAIL"));
}

#[test]
fn malformed_theme_exits_one_without_report() {
    let directory = tempfile::tempdir().expect("temp directory");
    let path = directory.path().join("bad.toml");
    fs::write(&path, "schema = 99\n[colors]\nblack = \"#000000\"\n").expect("write fixture");
    let output = binary()
        .args(["audit", path.to_str().expect("UTF-8 path")])
        .output()
        .expect("run palette-guard");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unsupported schema"));
}

fn kit_command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_creative-utilities-kit"));
    command
        .arg("palette-guard")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/crates/palette-guard"));
    command
}
