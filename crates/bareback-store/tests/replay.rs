use bareback_core::*;
use bareback_store::{EventLog, RunEvent};
use std::path::PathBuf;

fn temp_log(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "bareback-store-test-{}-{}",
        std::process::id(),
        tag
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("events.jsonl")
}

#[test]
fn replay_rebuilds_the_same_state_byte_for_byte() {
    let path = temp_log("replay");
    let _ = std::fs::remove_file(&path);
    let mut run = Run::new("run-1", "Example", Clearance::Cleared, "sha256:input");
    let mut log = EventLog::open(&path).unwrap();
    log.append(RunEvent::Created {
        run: Box::new(run.clone()),
    })
    .unwrap();
    // S0 exit: clearance is CLEARED and no census scope blocks it.
    assert!(run.advance().is_allow());
    log.append(RunEvent::StageAdvanced {
        run_id: run.id.clone(),
        from: Stage::S0IntakeCensus,
        to: Stage::S1Extraction,
    })
    .unwrap();
    let evidence = PlayEvidence {
        session_record_digest: "sha256:session".to_owned(),
        clip_digests: vec!["sha256:clip".to_owned()],
        runner: PlayRunner::NativeLinux,
    };
    log.append(RunEvent::PlayEvidenceRecorded {
        run_id: run.id.clone(),
        evidence,
    })
    .unwrap();

    let replayed_a = log.replay("run-1").unwrap();
    let replayed_b = EventLog::open(&path).unwrap().replay("run-1").unwrap();
    assert_eq!(replayed_a, replayed_b);
    assert_eq!(
        serde_json::to_string(&replayed_a).unwrap(),
        serde_json::to_string(&replayed_b).unwrap(),
        "replay must be byte-for-byte deterministic"
    );
    assert_eq!(replayed_a.stage, Stage::S1Extraction);
    assert!(replayed_a.play_evidence.is_some());
}

#[test]
fn tampered_log_fails_chain_verification() {
    let path = temp_log("tamper");
    let _ = std::fs::remove_file(&path);
    let mut log = EventLog::open(&path).unwrap();
    log.append(RunEvent::Created {
        run: Box::new(Run::new("run-1", "T", Clearance::Cleared, "sha256:i")),
    })
    .unwrap();
    drop(log);
    let mut text = std::fs::read_to_string(&path).unwrap();
    text = text
        .replace("\"Example\"", "\"Forged\"")
        .replace("\"T\"", "\"Forged\"");
    std::fs::write(&path, text).unwrap();
    assert!(
        EventLog::open(&path).is_err(),
        "a tampered log must not open"
    );
}

#[test]
fn snapshot_is_written_atomically_and_matches_replay() {
    let path = temp_log("snapshot");
    let _ = std::fs::remove_file(&path);
    let mut log = EventLog::open(&path).unwrap();
    log.append(RunEvent::Created {
        run: Box::new(Run::new("run-9", "Snap", Clearance::Cleared, "sha256:i")),
    })
    .unwrap();
    let snap = path.with_extension("snapshot.json");
    log.write_snapshot("run-9", &snap).unwrap();
    let parsed: Run = serde_json::from_str(&std::fs::read_to_string(&snap).unwrap()).unwrap();
    assert_eq!(parsed, log.replay("run-9").unwrap());
}
