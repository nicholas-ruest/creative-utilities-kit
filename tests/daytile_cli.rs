use predicates::prelude::*;
use std::fs;

fn fixture() -> &'static str {
    concat!(
        concat!(env!("CARGO_MANIFEST_DIR"), "/crates/daytile"),
        "/examples/activity.jsonl"
    )
}

#[test]
fn renders_and_protects_existing_output() {
    let directory = tempfile::tempdir().unwrap();
    let output = directory.path().join("heatmap.svg");
    kit_command()
        .args([
            "render",
            fixture(),
            "--output",
            output.to_str().unwrap(),
            "--year",
            "2026",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("rendered 8 populated days"));
    assert!(
        fs::read_to_string(&output)
            .unwrap()
            .contains("2026 calendar heatmap")
    );

    kit_command()
        .args([
            "render",
            fixture(),
            "--output",
            output.to_str().unwrap(),
            "--year",
            "2026",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("File exists"));
}

#[test]
fn emits_machine_readable_summary() {
    kit_command()
        .args(["summary", fixture(), "--year", "2026", "--aggregate", "sum"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"event_count\": 9"))
        .stdout(predicate::str::contains("\"busiest_day\": \"2026-11-10\""));
}

#[test]
fn reports_malformed_json_with_line_number() {
    let file = tempfile::NamedTempFile::new().unwrap();
    fs::write(file.path(), "{not json}\n").unwrap();
    kit_command()
        .args(["summary", file.path().to_str().unwrap(), "--year", "2026"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("line 1"));
}

fn kit_command() -> assert_cmd::Command {
    let mut command = assert_cmd::Command::new(env!("CARGO_BIN_EXE_creative-utilities-kit"));
    command
        .arg("daytile")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/crates/daytile"));
    command
}
