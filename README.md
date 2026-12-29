# BOILED Lightweight Harness

Estimate serial and parallel schedules for the same work graph. Check dependencies, readiness and completion using JSON on standard input. The CLI uses the [public Agent Flow kernels](https://github.com/hoony5/boiled-agent-flow/tree/56656b880aeb52aec5bf530788ade02da5fa9ff1) pinned in Cargo.lock.

## Run the example

Use stable Rust (edition 2024, 1.89 or newer), Git and a native C toolchain for bundled SQLite. The first build downloads public dependencies. No account, model, GPU or API key is required.

```sh
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --quiet -- agent-flow-core < examples/compare.json
```

PowerShell

```powershell
Get-Content -Raw examples/compare.json | cargo run --locked --quiet -- agent-flow-core
```

In the [example](examples/compare.json), Core can overlap with API followed by Store. Review waits for both branches.

| Workers | Projected duration | Calculation |
|---|---|---|
| 1 | 95–140 ms | Core + API + Store + Review |
| 2 | 55–80 ms | max(Core, API + Store) + Review |

These are synthetic input bounds. They exclude coordination overhead and do not measure model speed. See the [paired evaluation protocol](docs/paired-evaluation.md) for measuring real workloads.

## Interface

Send one JSON object per process, up to 2 MiB. Success returns an `agent-flow-portable/v1` envelope on stdout. Request errors return JSON on stderr and exit code 2. Duplicate JSON keys are rejected.

```json
{"op":"ballistic","request":{"op":"order","dependencies":{"review":["build"],"build":[]}}}
```

The result is `["build","review"]`. Use `{"op":"capabilities"}` to list the allowed Evidence operations. [Ballistic](https://github.com/hoony5/boiled-agent-flow/tree/56656b880aeb52aec5bf530788ade02da5fa9ff1/native/ballistic) accepts a nested request. [Evidence](https://github.com/hoony5/boiled-agent-flow/tree/56656b880aeb52aec5bf530788ade02da5fa9ff1/native/evidence) takes fields at the top level.

```json
{"op":"mission_progress","tasks":[{"stage":"review","acceptance":["smoke"],"passed_ac":[],"verified":true}]}
```

The status is INCOMPLETE. A verified flag alone cannot satisfy a missing acceptance check. Read the status directly because displayed percentages may round up.

## Scope

This offline CLI projects caller-supplied data. It never invokes a model, dispatches a worker, reads a run journal or grants approval. Scheduling a task does not start it. Provider adapters, role policies, chat UI and managed execution remain outside this distribution. A host must verify evidence, enforce resource limits and authorize side effects.
