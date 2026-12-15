#![forbid(unsafe_code)]
use serde_json::{Value, json};
use std::{
    io::{self, Read},
    process::ExitCode,
};

const LIMIT: usize = 2 * 1024 * 1024;
const OPS: &[&str] = &[
    "dependency_validate",
    "dependency_partition",
    "verification_schedule",
    "dispatch_priority",
    "dispatch_occupancy",
    "task_transition",
    "metric_project",
    "metrics_project",
    "mission_progress",
    "task_readiness",
    "milestone_rollup",
    "skill_rank",
];
const REV: &str = "fbdb6f410b08816ae4f9123ec45a9c38615070a0";

fn project(v: Value) -> Result<Value, String> {
    let object = v.as_object().ok_or("invalid_request")?;
    let op = object
        .get("op")
        .and_then(Value::as_str)
        .ok_or("invalid_operation")?;
    let result = match op {
        "capabilities" if object.len() == 1 => {
            json!({"ballistic":true,"evidence_operations":OPS,"policy_catalogue_count":0})
        }
        "ballistic" if object.len() == 2 && object.contains_key("request") => {
            let input = serde_json::to_vec(&v["request"]).map_err(|_| "encoding_failed")?;
            let mut reply = boiled_ballistic_core::respond(&input);
            if reply["ok"] != true {
                return Err(reply["error"]
                    .as_str()
                    .unwrap_or("projection_failed")
                    .into());
            }
            reply["result"].take()
        }
        other if OPS.contains(&other) => boiled_evidence_core::execute(v)?,
        _ => return Err("unsupported_request".into()),
    };
    Ok(
        json!({"schema":"agent-flow-portable/v1","source_revision":REV,"result":result,
        "execution_authorized":false,"managed_executor_attached":false,"independent_qa":false,"model_requests":0}),
    )
}

fn run() -> Result<Value, String> {
    if !std::env::args_os().skip(1).eq(["agent-flow-core"]) {
        return Err("expected_agent_flow_core".into());
    }
    let mut bytes = Vec::new();
    io::stdin()
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "input_failed")?;
    if bytes.len() > LIMIT {
        return Err("input_too_large".into());
    }
    project(boiled_json_input::parse(&bytes, LIMIT)?)
}

fn main() -> ExitCode {
    match run() {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("{}", json!({"error":reason}));
            ExitCode::from(2)
        }
    }
}
