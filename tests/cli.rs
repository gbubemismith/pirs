use assert_cmd::Command;
use predicates::prelude::*;

/// A fresh invocation of the compiled `pirs` binary.
fn pirs() -> Command {
    Command::cargo_bin("pirs").unwrap()
}

#[test]
fn version_prints_version_and_succeeds() {
    pirs()
        .arg("version")
        .assert()
        .success()
        .stdout(predicate::str::contains("pirs 0.1.0"));
}

#[test]
fn no_subcommand_fails_with_usage_error() {
    pirs()
        .assert()
        .failure()
        .stderr(predicate::str::contains("Usage"));
}

#[test]
fn run_without_prompt_fails() {
    pirs()
        .arg("run")
        .env("ANTHROPIC_API_KEY", "test-key")
        .assert()
        .failure()
        .stderr(predicate::str::contains("<PROMPT>"));
}

#[test]
fn run_without_api_key_fails() {
    pirs()
        .args(["run", "do the thing"])
        .env_remove("ANTHROPIC_API_KEY")
        .assert()
        .failure()
        .stderr(predicate::str::contains("--api-key"));
}

#[test]
fn run_with_invalid_timeout_fails() {
    pirs()
        .args([
            "run",
            "do the thing",
            "--api-key",
            "test-key",
            "--timeout",
            "bogus",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--timeout"));
}

#[test]
fn run_with_invalid_system_prompt_mode_fails() {
    pirs()
        .args([
            "run",
            "do the thing",
            "--api-key",
            "test-key",
            "--system-prompt-mode",
            "bogus",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("append").and(predicate::str::contains("replace")));
}
