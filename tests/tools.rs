use std::sync::Arc;

use pirs::tools::{
    Registry, Tool, bash::BashTool, file_read::FileReadTool, file_write::FileWriteTool,
};
use serde_json::json;
use tempfile::tempdir;

#[tokio::test]
async fn file_write_then_read_roundtrip() {
    let dir = tempdir().unwrap();
    let writer = FileWriteTool::new(Arc::from(dir.path()));
    let reader = FileReadTool::new(Arc::from(dir.path()));

    let write_out = writer
        .execute(json!({ "path": "hello.txt", "contents": "world" }))
        .await
        .unwrap();
    assert!(write_out.contains("wrote 5 bytes"));

    let read_out = reader
        .execute(json!({ "path": "hello.txt" }))
        .await
        .unwrap();
    assert_eq!(read_out, "world");
}

#[tokio::test]
async fn file_read_rejects_traversal() {
    let dir = tempdir().unwrap();
    let reader = FileReadTool::new(Arc::from(dir.path()));

    let err = reader
        .execute(json!({ "path": "../etc/passwd" }))
        .await
        .unwrap_err();
    assert!(err.to_string().contains(".."));
}

#[tokio::test]
async fn bash_runs_command() {
    let dir = tempdir().unwrap();
    let bash = BashTool::new(Arc::from(dir.path()));

    let out = bash
        .execute(json!({ "command": "echo hello" }))
        .await
        .unwrap();
    assert!(out.contains("hello"));
    assert!(out.contains("exit code: 0"));
}

#[tokio::test]
async fn bash_timeout_works() {
    let dir = tempdir().unwrap();
    let bash = BashTool::new(Arc::from(dir.path()));

    let out = bash
        .execute(json!({ "command": "sleep 5", "timeout_secs": 1 }))
        .await
        .unwrap();
    assert!(out.contains("timed out"));
}

#[tokio::test]
async fn bash_truncates_long_multibyte_output_without_panicking() {
    let dir = tempdir().unwrap();
    let bash = BashTool::new(Arc::from(dir.path()));

    // 60,000 two-byte 'é's: about 120 KB, over the 100 KB cap. The tool's
    // 15-byte "--- stdout ---\n" header makes the 100 KB cut land inside an 'é'.
    let out = bash
        .execute(json!({ "command": "for i in $(seq 1 60000); do printf 'é'; done" }))
        .await
        .expect("output over the cap must be truncated, not panic");
    assert!(
        out.contains("[...output truncated]"),
        "output over 100 KB should carry the truncation marker"
    );
}

#[tokio::test]
async fn file_read_truncates_large_multibyte_file_without_panicking() {
    let dir = tempdir().unwrap();
    let contents = format!("a{}", "é".repeat(60_000));
    std::fs::write(dir.path().join("big.txt"), &contents).unwrap();
    let reader = FileReadTool::new(Arc::from(dir.path()));

    let out = reader
        .execute(json!({ "path": "big.txt" }))
        .await
        .expect("a file over the cap must be truncated, not panic");
    assert!(
        out.contains("[...truncated, file is 120001 bytes total]"),
        "the marker should report the file's full size"
    );
}

#[test]
fn registry_lists_tools_in_name_order() {
    let registry = Registry::standard(Arc::from(std::path::Path::new(".")));
    let names: Vec<String> = registry.definitions().into_iter().map(|d| d.name).collect();
    assert_eq!(
        names,
        ["bash", "file_read", "file_write"],
        "a stable order keeps the request identical between runs, so prompt caching works"
    );
}
