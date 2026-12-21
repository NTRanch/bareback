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
fn seeded_backlog_shape_after_loop_iteration_3() {
    // Iteration 1 (2026-12-20): BB-S3-REF addressed by the 0.551
    // adaptation landing; BB-S5 (stale primo registry copy) added.
    // Iteration 2 (2026-12-20): BB-S5 addressed by the hash-verified
    // registry sync (Pax ruling 5).
    // Iteration 3 (2026-12-21): the verification grill seeded BB-S6
    // (trait-only production clients) and BB-S7 (event store cannot
    // persist skill resolutions / MCP call records), both Active.
    let backlog = seeded_backlog();
    assert_eq!(backlog.len(), 7);
    assert_eq!(seeded_active_count(), 4);
    assert_eq!(
        backlog
            .iter()
            .filter(|b| b.disposition == BacklogDisposition::Reference)
            .count(),
        3
    );
    let s3 = backlog.iter().find(|b| b.id == "BB-S3-REF").unwrap();
    assert!(
        s3.addressed_by
            .as_deref()
            .is_some_and(|by| by.contains("d2038c3")),
        "BB-S3-REF must name its landing: {s3:?}"
    );
    for active in ["BB-S1", "BB-S4", "BB-S6", "BB-S7"] {
        let rec = backlog.iter().find(|b| b.id == active).unwrap();
        assert!(rec.addressed_by.is_none(), "{active} is still open");
    }
    let s5 = backlog.iter().find(|b| b.id == "BB-S5").unwrap();
    assert!(
        s5.addressed_by
            .as_deref()
            .is_some_and(|by| by.contains("8c19fdac")),
        "BB-S5 must name its sync hash: {s5:?}"
    );
    let keys: Vec<&str> = backlog.iter().map(|b| b.recurrence_key.as_str()).collect();
    let mut dedup = keys.clone();
    dedup.sort_unstable();
    dedup.dedup();
    assert_eq!(keys.len(), dedup.len(), "recurrence keys must be unique");
}

#[test]
fn custom_subclass_of_a_sex_class_reconciled_without_handoff_is_refused() {
    // Loop iteration 1: a taxonomy-derived Custom subclass inherits
    // the parent class's hand-off discipline. Reconciling it with
    // no hand-off must fire the same structural defect as the named
    // class.
    let subclass = ArtefactClass::Custom("sex_act_animations.hypnosis_variant".to_owned());
    assert!(subclass.is_sex_content_class());
    let mut run = fully_reconciled_run();
    run.census.set(
        subclass.clone(),
        reconciled_record(ClassState::Adapted, None),
    );
    let decision = decide_closure(&run);
    match decision {
        GateDecision::Refuse { reasons } => assert!(
            reasons.iter().any(|r| matches!(
                r,
                GateRefusal::SexClassMissingHandoff { class } if *class == subclass
            )),
            "{reasons:?}"
        ),
        GateDecision::Allow => panic!("must refuse"),
    }
}

#[test]
fn custom_subclass_of_a_sex_class_with_a_handoff_passes_the_structural_gate() {
    // The missing-hand-off defect must not fire once a hand-off is
    // named. (Iteration 1 enforced presence; iteration 2 adds kind
    // inheritance — this case names the parent's own kind, a
    // DialogueSurface for a sex_dialogue subclass, so it passes
    // under both rules.)
    let subclass = ArtefactClass::Custom("sex_dialogue_extended".to_owned());
    assert!(subclass.is_sex_content_class());
    let mut run = fully_reconciled_run();
    run.census.set(
        subclass,
        reconciled_record(
            ClassState::Adapted,
            Some(HandoffTarget::DialogueSurface {
                surface: "fathom".to_owned(),
            }),
        ),
    );
    assert!(run.close().is_allow());
}

#[test]
fn generic_prefixed_custom_class_is_not_sex_content() {
    // The prefix rule must not over-fire: subclasses of the generic
    // buckets stay generic and need no hand-off.
    for name in ["assets_extra", "data.archive", "code.gen"] {
        let class = ArtefactClass::Custom(name.to_owned());
        assert!(!class.is_sex_content_class(), "{name}");
        let mut run = fully_reconciled_run();
        run.census
            .set(class, reconciled_record(ClassState::Adapted, None));
        assert!(run.close().is_allow(), "{name} must not demand a hand-off");
    }
    // And an unrelated Custom name is untouched by the rule.
    assert!(!ArtefactClass::Custom("unity.shader_graph".to_owned()).is_sex_content_class());
}

#[test]
fn custom_subclass_inherits_the_parents_handoff_kinds() {
    // Loop iteration 2 (Pax ruling 1, 2026-12-20): kind
    // inheritance. A subclass of sex_act_animations reconciled
    // through an audio surface — presence satisfied, kind wrong —
    // must fire SexClassWrongHandoff; the parent's own kind passes.
    let subclass = ArtefactClass::Custom("sex_act_animations.hypnosis_variant".to_owned());
    let mut run = fully_reconciled_run();
    run.census.set(
        subclass.clone(),
        reconciled_record(
            ClassState::Adapted,
            Some(HandoffTarget::AudioSurface {
                surface: "fathom".to_owned(),
            }),
        ),
    );
    match decide_closure(&run) {
        GateDecision::Refuse { reasons } => assert!(
            reasons.iter().any(|r| matches!(
                r,
                GateRefusal::SexClassWrongHandoff { class } if *class == subclass
            )),
            "{reasons:?}"
        ),
        GateDecision::Allow => panic!("audio hand-off for an animations subclass must refuse"),
    }
    let mut run = fully_reconciled_run();
    run.census.set(
        subclass,
        reconciled_record(
            ClassState::Adapted,
            Some(HandoffTarget::EngineAnimation {
                engine: "torogao".to_owned(),
            }),
        ),
    );
    assert!(run.close().is_allow());
}

#[test]
fn mechanics_subclass_inherits_mechanics_specification_kinds() {
    // sex_act_mechanics.<aspect> inherits the mechanics kinds:
    // an engine-animation hand-off refuses, a mechanics
    // specification passes.
    let subclass = ArtefactClass::Custom("sex_act_mechanics.hypnosis_variant".to_owned());
    assert_eq!(
        subclass.taxonomy_parent(),
        Some(ArtefactClass::SexActMechanics)
    );
    let mut run = fully_reconciled_run();
    run.census.set(
        subclass.clone(),
        reconciled_record(
            ClassState::Adapted,
            Some(HandoffTarget::EngineAnimation {
                engine: "torogao".to_owned(),
            }),
        ),
    );
    match decide_closure(&run) {
        GateDecision::Refuse { reasons } => assert!(
            reasons.iter().any(|r| matches!(
                r,
                GateRefusal::SexClassWrongHandoff { class } if *class == subclass
            )),
            "{reasons:?}"
        ),
        GateDecision::Allow => panic!("animation hand-off for a mechanics subclass must refuse"),
    }
    let mut run = fully_reconciled_run();
    run.census.set(
        subclass,
        reconciled_record(
            ClassState::Adapted,
            Some(HandoffTarget::MechanicsSpecification {
                home: "bareback-specs".to_owned(),
            }),
        ),
    );
    assert!(run.close().is_allow());
}

#[test]
fn deepest_taxonomy_parent_wins_for_kind_inheritance() {
    // The longest matching parent name resolves: a vaginal-orgasm
    // aspect is judged by the sub-class, an exact-name Custom is
    // judged as the class itself, and the iteration-2
    // representation families resolve to no parent at all.
    let deep = ArtefactClass::Custom("sex_act_mechanics.orgasm.vaginal.milk_pump".to_owned());
    assert_eq!(
        deep.taxonomy_parent(),
        Some(ArtefactClass::SexActMechanicsVaginalOrgasm)
    );
    let exact = ArtefactClass::Custom("sex_act_animations".to_owned());
    assert_eq!(
        exact.taxonomy_parent(),
        Some(ArtefactClass::SexActAnimations)
    );
    assert_eq!(
        ArtefactClass::Custom("shaders.unity".to_owned()).taxonomy_parent(),
        None
    );
    assert_eq!(
        ArtefactClass::Custom("animation_model.pgmmv_keyframe_interp".to_owned()).taxonomy_parent(),
        None
    );
}

#[test]
fn underscore_subclass_inherits_kinds_too() {
    // The `<name>_` prefix form inherits kinds exactly like the
    // dotted form (iteration 1 walked world_creation_2 as sex
    // content; iteration 2 holds it to world-building kinds).
    let subclass = ArtefactClass::Custom("world_creation_2".to_owned());
    assert_eq!(
        subclass.taxonomy_parent(),
        Some(ArtefactClass::WorldCreation)
    );
    let mut run = fully_reconciled_run();
    run.census.set(
        subclass.clone(),
        reconciled_record(
            ClassState::Adapted,
            Some(HandoffTarget::AudioSurface {
                surface: "fathom".to_owned(),
            }),
        ),
    );
    assert!(!run.close().is_allow());
    let mut run = fully_reconciled_run();
    run.census.set(
        subclass,
        reconciled_record(
            ClassState::Adapted,
            Some(HandoffTarget::WorldBuilding {
                home: "torogao".to_owned(),
            }),
        ),
    );
    assert!(run.close().is_allow());
}

#[test]
fn new_subclass_families_carry_no_invented_handoff_discipline() {
    // Iteration 2 seeds animation_model.<family> and
    // shaders.<engine> as representation subclasses (Pax rulings
    // 2 and 3): neither is taxonomy-derived, so no hand-off is
    // demanded and no kind discipline is invented for them.
    for name in [
        "animation_model.pgmmv_keyframe_interp",
        "animation_model.gamemaker_sprite_frames",
        "shaders.unity",
        "shaders.gamemaker",
    ] {
        let class = ArtefactClass::Custom(name.to_owned());
        assert!(!class.is_sex_content_class(), "{name}");
        assert!(class.taxonomy_parent().is_none(), "{name}");
        let mut run = fully_reconciled_run();
        run.census
            .set(class, reconciled_record(ClassState::Adapted, None));
        assert!(run.close().is_allow(), "{name} must not demand a hand-off");
    }
}
