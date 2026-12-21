//! Adversarial closure tests (Phase 1 gate): closing with an
//! unreconciled class must be *impossible*, not discouraged, and the
//! three NSFW content classes reconcile only by name, with admissible
//! hand-offs.

use bareback_core::backlog::{BacklogDisposition, seeded_active_count, seeded_backlog};
use bareback_core::*;

fn reconciled_record(state: ClassState, handoff: Option<HandoffTarget>) -> ClassRecord {
    ClassRecord {
        state,
        scope_stage: Stage::S3Adaptation,
        evidence_digests: vec!["sha256:evidence".to_owned()],
        handoff,
        owner_ruling_id: None,
    }
}

fn handoff_for(class: &ArtefactClass) -> HandoffTarget {
    match class {
        ArtefactClass::SexActAnimations => HandoffTarget::EngineAnimation {
            engine: "torogao".to_owned(),
        },
        ArtefactClass::SexActSound => HandoffTarget::AudioSurface {
            surface: "fathom".to_owned(),
        },
        ArtefactClass::SexDialogue => HandoffTarget::DialogueSurface {
            surface: "fathom".to_owned(),
        },
        ArtefactClass::WorldCreation => HandoffTarget::WorldBuilding {
            home: "torogao".to_owned(),
        },
        ArtefactClass::CharacterCreation => HandoffTarget::CharacterSystem {
            home: "torogao".to_owned(),
        },
        ArtefactClass::JigglePhysics => HandoffTarget::PhysicsTooling {
            surface: "torogao".to_owned(),
        },
        ArtefactClass::ExpressionSystems => HandoffTarget::ExpressionTooling {
            surface: "torogao".to_owned(),
        },
        ArtefactClass::SexToyUse => HandoffTarget::ToyInteractionSpecification {
            home: "bareback-specs".to_owned(),
        },
        ArtefactClass::HypnosisMechanics => HandoffTarget::MechanicsSpecification {
            home: "bareback-specs".to_owned(),
        },
        ArtefactClass::HypnosisEffects => HandoffTarget::EffectsTooling {
            surface: "torogao".to_owned(),
        },
        ArtefactClass::HypnosisDialogue => HandoffTarget::DialogueSurface {
            surface: "fathom".to_owned(),
        },
        c if c.is_mechanics_subclass() || *c == ArtefactClass::SexActMechanics => {
            HandoffTarget::MechanicsSpecification {
                home: "bareback-specs".to_owned(),
            }
        }
        _ => HandoffTarget::FleetHome {
            home: "torogao".to_owned(),
        },
    }
}

fn fully_reconciled_run() -> Run {
    let mut run = Run::new("run-1", "Example", Clearance::Cleared, "sha256:input");
    run.stage = Stage::S6ClosureCensus;
    run.play_evidence = Some(PlayEvidence {
        session_record_digest: "sha256:session".to_owned(),
        clip_digests: vec!["sha256:clip".to_owned()],
        runner: PlayRunner::NativeLinux,
    });
    for class in ArtefactClass::MANDATORY {
        let handoff = handoff_for(&class);
        run.census
            .set(class, reconciled_record(ClassState::Adapted, Some(handoff)));
    }
    run
}

#[test]
fn closure_refuses_while_any_class_is_unreconciled() {
    let mut run = fully_reconciled_run();
    run.census.set(
        ArtefactClass::Data,
        reconciled_record(ClassState::Verified, None),
    );
    let decision = run.close();
    assert!(!decision.is_allow(), "closure must refuse: {decision:?}");
    assert_ne!(run.state, RunState::Closed);
    assert!(run.report().contains("Residual: 1 unreconciled"));
}

#[test]
fn closure_refuses_when_bulk_assets_reconciled_but_sex_classes_are_not() {
    // The Owner-addition adversarial case: generic buckets reconciled,
    // the three named NSFW classes left unseen. Not a closure.
    let mut run = fully_reconciled_run();
    let named = [
        ArtefactClass::SexActAnimations,
        ArtefactClass::SexActSound,
        ArtefactClass::SexActMechanics,
        ArtefactClass::SexDialogue,
        ArtefactClass::WorldCreation,
        ArtefactClass::CharacterCreation,
        ArtefactClass::JigglePhysics,
        ArtefactClass::ExpressionSystems,
        ArtefactClass::SexToyUse,
        ArtefactClass::SexActMechanicsVaginalOrgasm,
        ArtefactClass::SexActMechanicsClitoralOrgasm,
        ArtefactClass::SexActMechanicsBreastOrgasm,
        ArtefactClass::SexActMechanicsAnalOrgasm,
        ArtefactClass::SexActMechanicsSuccessiveOrgasmChains,
        ArtefactClass::HypnosisMechanics,
        ArtefactClass::HypnosisEffects,
        ArtefactClass::HypnosisDialogue,
    ];
    for class in &named {
        run.census
            .set(class.clone(), ClassRecord::unseen(Stage::S3Adaptation));
    }
    let decision = run.close();
    assert!(!decision.is_allow());
    let report = run.report();
    for class in &named {
        assert!(
            report.contains(&class.name()),
            "{report} missing {}",
            class.name()
        );
    }
}

#[test]
fn sex_class_reconciled_without_named_handoff_is_refused() {
    let mut run = fully_reconciled_run();
    run.census.set(
        ArtefactClass::SexActAnimations,
        reconciled_record(ClassState::Adapted, None),
    );
    let decision = decide_closure(&run);
    match decision {
        GateDecision::Refuse { reasons } => assert!(
            reasons.iter().any(|r| matches!(
                r,
                GateRefusal::SexClassMissingHandoff {
                    class: ArtefactClass::SexActAnimations
                }
            )),
            "{reasons:?}"
        ),
        GateDecision::Allow => panic!("must refuse"),
    }
}

#[test]
fn sex_class_with_wrong_handoff_kind_is_refused() {
    let mut run = fully_reconciled_run();
    run.census.set(
        ArtefactClass::SexActSound,
        reconciled_record(
            ClassState::Adapted,
            Some(HandoffTarget::EngineAnimation {
                engine: "torogao".to_owned(),
            }),
        ),
    );
    assert!(!decide_closure(&run).is_allow());
}

#[test]
fn exclusion_without_owner_ruling_is_refused() {
    let mut run = fully_reconciled_run();
    run.census.set(
        ArtefactClass::SexActMechanics,
        reconciled_record(ClassState::Excluded, None),
    );
    assert!(!decide_closure(&run).is_allow());
}

#[test]
fn fully_reconciled_run_closes_and_reports_zero_residual() {
    let mut run = fully_reconciled_run();
    let decision = run.close();
    assert!(decision.is_allow(), "{decision:?}");
    assert_eq!(run.state, RunState::Closed);
    let report = run.report();
    assert!(report.contains("complete"), "{report}");
    assert!(
        report.contains("Residual: 0 unreconciled classes."),
        "{report}"
    );
}

#[test]
fn no_report_claims_complete_without_the_residual_line() {
    // Every non-closed report must say "not complete" and carry the
    // residual line; the closed report pairs "complete" with it.
    let run = Run::new("run-x", "T", Clearance::Cleared, "sha256:i");
    let report = run.report();
    assert!(report.contains("not complete"), "{report}");
    assert!(report.contains("Residual:"), "{report}");
    assert_eq!(
        run.census.missing_mandatory().len(),
        0,
        "the standard census carries every mandatory class by name"
    );
    assert_eq!(
        run.census.unreconciled().len(),
        ArtefactClass::MANDATORY.len()
    );
}

#[test]
fn wine_or_replay_play_evidence_never_closes() {
    for runner in [
        PlayRunner::Wine,
        PlayRunner::Proton,
        PlayRunner::HarnessReplay,
    ] {
        let mut run = fully_reconciled_run();
        run.play_evidence = Some(PlayEvidence {
            session_record_digest: "sha256:s".to_owned(),
            clip_digests: vec!["sha256:c".to_owned()],
            runner,
        });
        assert!(!run.close().is_allow(), "{runner:?} must not close a run");
    }
}

#[test]
fn uncleared_and_never_touch_titles_cannot_progress() {
    let mut run = Run::new("run-u", "T", Clearance::Undetermined, "sha256:i");
    assert!(!run.advance().is_allow());
    let never = Run::new("run-n", "T", Clearance::NeverTouch, "sha256:i");
    assert!(!never.can_enqueue());
    let excluded = Run::new("run-e", "T", Clearance::Excluded, "sha256:i");
    assert!(!excluded.can_enqueue());
}

#[test]
fn input_hash_drift_blocks_stage_exit() {
    let mut run = Run::new("run-d", "T", Clearance::Cleared, "sha256:a");
    run.observed_input_digest = Some("sha256:b".to_owned());
    assert!(!decide_stage_exit(&run, Stage::S0IntakeCensus).is_allow());
}

#[test]
fn seeded_backlog_has_two_active_and_two_references() {
    let backlog = seeded_backlog();
    assert_eq!(backlog.len(), 4);
    assert_eq!(seeded_active_count(), 2);
    assert_eq!(
        backlog
            .iter()
            .filter(|b| b.disposition == BacklogDisposition::Reference)
            .count(),
        2
    );
    let keys: Vec<&str> = backlog.iter().map(|b| b.recurrence_key.as_str()).collect();
    let mut dedup = keys.clone();
    dedup.sort_unstable();
    dedup.dedup();
    assert_eq!(keys.len(), dedup.len(), "recurrence keys must be unique");
}
