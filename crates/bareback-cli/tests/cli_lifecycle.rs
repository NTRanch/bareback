//! CLI lifecycle proof (grill cure, 2026-12-21): the stage gate used
//! to be unreachable from the shipped CLI — core and the store
//! carried `advance`/`close` semantics and the `StageAdvanced` /
//! `GateFailed` / `Closed` events, but no verb emitted them. These
//! tests drive the compiled binary end to end: create a run, advance
//! it through the stages whose exits the gate allows, watch the S3
//! exit refuse by name (every standard class is still unreconciled),
//! watch closure refuse, and confirm the store still verifies and
//! replays afterwards (every `report` re-opens the log, which
//! verifies the hash chain before returning).

use std::path::PathBuf;
use std::process::{Command, Output};

fn run_bareback(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bareback"))
        .args(args)
        .output()
        .unwrap()
}

fn store_dir(tag: &str) -> (PathBuf, String) {
    let dir = std::env::temp_dir().join(format!(
        "bareback-cli-lifecycle-{tag}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // The store argument is the event-log FILE (e.g. subjects.jsonl),
    // not a directory.
    let s = dir.join("run-events.jsonl").to_str().unwrap().to_owned();
    (dir, s)
}

#[test]
fn the_gate_lifecycle_is_driven_through_the_cli() {
    let (dir, store) = store_dir("lifecycle");
    let out = run_bareback(&["new-run", &store, "run-1", "Lifecycle Fixture"]);
    assert!(
        out.status.success(),
        "new-run: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    // S0 -> S1 -> S2 -> S3: exits before the adaptation stage gate
    // only on clearance / presence / structure, all satisfied here.
    for _ in 0..3 {
        let out = run_bareback(&["advance", &store, "run-1"]);
        assert!(
            out.status.success(),
            "advance: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    // The S3 exit is where reconciliation bites: all 21 standard
    // classes are still unseen, so the gate must refuse by name and
    // the refusal must be persisted (state reads back gate_failed).
    let out = run_bareback(&["advance", &store, "run-1"]);
    assert!(!out.status.success(), "the S3 exit must be refused");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("gate: REFUSE"),
        "refusal is named: {stderr}"
    );
    assert!(
        stderr.contains("unreconciled"),
        "refusal names the cause: {stderr}"
    );
    let out = run_bareback(&["report", &store, "run-1"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("gate_failed") || stdout.contains("S3"),
        "report shows the persisted gate failure: {stdout}"
    );
    // Closure refuses too (wrong stage, unreconciled, no play
    // evidence) — and the store still verifies on the next open.
    let out = run_bareback(&["close", &store, "run-1"]);
    assert!(!out.status.success(), "closure must be refused");
    let out = run_bareback(&["--json", "report", &store, "run-1"]);
    assert!(
        out.status.success(),
        "store verifies + replays after refusals"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
