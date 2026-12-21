//! Character runs ride the same hash-chained log as game runs:
//! replay rebuilds them deterministically, and each run type's
//! replay ignores the other's events.

use bareback_core::character::{
    AnimEvidence, AnimRunner, CharacterClass, CharacterClassRecord, CharacterHandoff, CharacterRun,
    CharacterSubject,
};
use bareback_core::{ClassState, Clearance, Run, Stage};
use bareback_store::{CharacterRunEvent, EventLog, RunEvent};
use std::path::PathBuf;

fn temp_log(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "bareback-char-replay-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("events.jsonl")
}

fn reconciled_character() -> CharacterRun {
    let mut run = CharacterRun::new(
        "char-9",
        "Replayed",
        CharacterSubject::MeshRigPackage {
            package: "replay.pkg".to_owned(),
        },
        Clearance::Cleared,
        "sha256:input",
    );
    run.census.set(
        CharacterClass::MorphsBlendshapes,
        CharacterClassRecord {
            state: ClassState::Adapted,
            scope_stage: Stage::S3Adaptation,
            evidence_digests: vec!["sha256:morph".to_owned()],
            handoff: Some(CharacterHandoff::MorphTooling {
                surface: "torogao".to_owned(),
            }),
            owner_ruling_id: None,
        },
    );
    run
}

#[test]
fn character_run_replays_deterministically_from_the_shared_log() {
    let path = temp_log("det");
    let mut log = EventLog::open(&path).unwrap();
    let run = reconciled_character();
    log.append(RunEvent::Character(CharacterRunEvent::Created {
        run: Box::new(run.clone()),
    }))
    .unwrap();
    log.append(RunEvent::Character(
        CharacterRunEvent::AnimEvidenceRecorded {
            run_id: run.id.clone(),
            evidence: AnimEvidence {
                session_record_digest: "sha256:session".to_owned(),
                clip_digests: vec!["sha256:clip".to_owned()],
                runner: AnimRunner::NativeLinux,
            },
        },
    ))
    .unwrap();

    let reopened = EventLog::open(&path).unwrap();
    let first = reopened.replay_character("char-9").unwrap();
    let second = reopened.replay_character("char-9").unwrap();
    assert_eq!(first, second, "replay must be deterministic");
    assert_eq!(
        first
            .census
            .get(&CharacterClass::MorphsBlendshapes)
            .unwrap()
            .state,
        ClassState::Adapted
    );
    assert!(first.anim_evidence.is_some());
    // The game replay path does not see the character run.
    assert!(reopened.replay("char-9").is_err());
}

#[test]
fn game_and_character_runs_coexist_in_one_log() {
    let path = temp_log("mix");
    let mut log = EventLog::open(&path).unwrap();
    let game = Run::new("run-9", "Game", Clearance::Cleared, "sha256:g");
    log.append(RunEvent::Created {
        run: Box::new(game.clone()),
    })
    .unwrap();
    let character = reconciled_character();
    log.append(RunEvent::Character(CharacterRunEvent::Created {
        run: Box::new(character.clone()),
    }))
    .unwrap();

    let reopened = EventLog::open(&path).unwrap();
    assert_eq!(reopened.replay("run-9").unwrap(), game);
    assert_eq!(reopened.replay_character("char-9").unwrap(), character);
    let snapshot = reopened
        .write_character_snapshot("char-9", path.with_file_name("char-snapshot.json"))
        .unwrap();
    let text = std::fs::read_to_string(&snapshot).unwrap();
    let restored: CharacterRun = serde_json::from_str(&text).unwrap();
    assert_eq!(restored, character);
}
