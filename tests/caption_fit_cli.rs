use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

const SAMPLE: &str =
    "1\n00:00:10,000 --> 00:00:12,000\nFirst cue\n\n2\n00:10:00,000 --> 00:10:02,000\nLast cue\n";

#[test]
fn retimes_from_two_anchors_and_reports_json() {
    let directory = tempdir().unwrap();
    let input = directory.path().join("input.srt");
    let output = directory.path().join("output.srt");
    fs::write(&input, SAMPLE).unwrap();

    kit_command()
        .args([
            input.to_str().unwrap(),
            "--output",
            output.to_str().unwrap(),
            "--anchor",
            "00:00:10,000=00:00:12,000",
            "--anchor",
            "00:10:00,000=00:10:03,000",
            "--report",
            "json",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"cues\": 2"))
        .stdout(predicate::str::contains("\"shift_at_end_ms\": 3003"));

    let result = fs::read_to_string(output).unwrap();
    assert!(result.contains("00:00:12,000 --> 00:00:14,003"));
    assert!(result.contains("00:10:03,000 --> 00:10:05,003"));
}

#[test]
fn protects_existing_destination() {
    let directory = tempdir().unwrap();
    let input = directory.path().join("input.srt");
    let output = directory.path().join("output.srt");
    fs::write(&input, SAMPLE).unwrap();
    fs::write(&output, "keep me").unwrap();

    kit_command()
        .args([
            input.to_str().unwrap(),
            "--output",
            output.to_str().unwrap(),
            "--anchor",
            "00:00:00,000=00:00:01,000",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("failed to create"));

    assert_eq!(fs::read_to_string(output).unwrap(), "keep me");
}

#[test]
fn rejects_negative_result_without_creating_destination() {
    let directory = tempdir().unwrap();
    let input = directory.path().join("input.srt");
    let output = directory.path().join("output.srt");
    fs::write(&input, SAMPLE).unwrap();

    kit_command()
        .args([
            input.to_str().unwrap(),
            "--output",
            output.to_str().unwrap(),
            "--anchor",
            "00:01:00,000=00:00:00,000",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("would begin before"));

    assert!(!output.exists());
}

fn kit_command() -> assert_cmd::Command {
    let mut command = assert_cmd::Command::new(env!("CARGO_BIN_EXE_creative-utilities-kit"));
    command
        .arg("caption-fit")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/crates/caption-fit"));
    command
}
