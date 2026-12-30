use serde_json::{Value, json};
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn invoke(raw: &str, success: bool) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_boiled-lightweight-harness"))
        .arg("agent-flow-core")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(raw.as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    assert_eq!(o.status.code(), Some(if success { 0 } else { 2 }), "{o:?}");
    if success {
        let v: Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(v["source_revision"], env!("BOILED_AGENT_FLOW_REVISION"));
        for key in [
            "independent_qa",
            "execution_authorized",
            "managed_executor_attached",
        ] {
            assert_eq!(v[key], false);
        }
        assert_eq!(v["model_requests"], 0);
        v["result"].clone()
    } else {
        assert!(o.stdout.is_empty());
        let v: Value = serde_json::from_slice(&o.stderr).unwrap();
        assert!(v["error"].is_string());
        v
    }
}
#[test]
fn serial_sum_and_parallel_critical_path() {
    let r = invoke(include_str!("../examples/compare.json"), true);
    assert_eq!(
        r["serial"]["selected"]["window_ms"],
        json!({"lower":95,"upper":140})
    );
    assert_eq!(
        r["scaled"]["selected"]["window_ms"],
        json!({"lower":55,"upper":80})
    );
}
#[test]
fn readiness_does_not_authorize_execution() {
    assert_eq!(
        invoke(
            r#"{"op":"task_readiness","enabled":true,"dependencies":[],"components":[]}"#,
            true
        )["ready"],
        true
    );
    assert_eq!(
        invoke(
            r#"{"op":"task_readiness","enabled":false,"dependencies":[],"components":[]}"#,
            true
        )["ready"],
        false
    );
}
#[test]
fn unknown_and_incomplete_are_preserved() {
    let m = invoke(
        r#"{"op":"metric_project","metric":{"kind":"counter","target":10,"operator":">=","minimum_samples":1},"observations":[]}"#,
        true,
    );
    assert!(m.get("current").unwrap().is_null());
    assert_eq!(m["passed"], false);
    let r = invoke(
        r#"{"op":"mission_progress","tasks":[{"stage":"qa","acceptance":["smoke"],"passed_ac":[],"verified":true}]}"#,
        true,
    );
    assert_eq!(r["status"], "INCOMPLETE");
}
#[test]
fn reject_cycles_ambiguous_json_and_host_operations() {
    for input in [
        r#"{"op":"ballistic","request":{"op":"order","dependencies":{"a":["b"],"b":["a"]}}}"#,
        r#"{"op":"capabilities","op":"capabilities"}"#,
        r#"{"op":"artifact_read","path":"Cargo.toml"}"#,
        r#"{"op":"agent-flow-managed"}"#,
    ] {
        invoke(input, false);
    }
}
#[test]
fn input_bound() {
    assert_eq!(
        invoke(&" ".repeat(2097153), false)["error"],
        "input_too_large"
    );
}
