//! Adversarial tests for the character-creation profile: closing a
//! character run with an unreconciled class must be impossible, every
//! named class reconciles only with an admissible hand-off, the
//! anatomy parameter census cannot be bypassed in bulk, and the
//! animation gate accepts only native rig-driven animation evidence.

use bareback_core::character::*;
use bareback_core::{ClassState, Clearance, RunState, Stage};

fn rec(state: ClassState, handoff: Option<CharacterHandoff>) -> CharacterClassRecord {
    CharacterClassRecord {
        state,
        scope_stage: Stage::S3Adaptation,
        evidence_digests: vec!["sha256:evidence".to_owned()],
        handoff,
        owner_ruling_id: None,
    }
}

fn handoff_for(class: &CharacterClass) -> CharacterHandoff {
    match class {
        CharacterClass::MeshGeometry => CharacterHandoff::ParametricFactory {
            home: "torogao".to_owned(),
        },
        CharacterClass::SkeletonRig => CharacterHandoff::RigTooling {
            surface: "torogao".to_owned(),
        },
        CharacterClass::MorphsBlendshapes => CharacterHandoff::MorphTooling {
            surface: "torogao".to_owned(),
        },
        CharacterClass::AnatomyParameters => CharacterHandoff::ParametricFactory {
            home: "torogao".to_owned(),
        },
        CharacterClass::SkinMaterials => CharacterHandoff::MaterialTooling {
            surface: "torogao".to_owned(),
        },
        CharacterClass::Hair => CharacterHandoff::ParametricFactory {
            home: "torogao".to_owned(),
        },
        CharacterClass::CharacterPhysics => CharacterHandoff::PhysicsTooling {
            surface: "torogao".to_owned(),
        },
        CharacterClass::ExpressionSets => CharacterHandoff::ExpressionTooling {
            surface: "torogao".to_owned(),
        },
        CharacterClass::CharacterAnimation => CharacterHandoff::AnimationTooling {
            engine: "torogao".to_owned(),
        },
        CharacterClass::Custom(_) => CharacterHandoff::Skill {
            skill_id: "SK-0000".to_owned(),
        },
    }
}

fn param(name: &str, state: ClassState) -> ParameterRecord {
    ParameterRecord {
        parameter: AnatomyParameter {
            name: name.to_owned(),
            kind: AnatomyParameterKind::UnitInterval,
            range: Some((0.0, 1.0)),
            neutral: Some(0.5),
        },
        state,
        evidence_digests: vec!["sha256:param".to_owned()],
    }
}

fn fully_reconciled_run() -> CharacterRun {
    let mut run = CharacterRun::new(
        "char-1",
        "Example",
        CharacterSubject::MeshRigPackage {
            package: "example.pkg".to_owned(),
        },
        Clearance::Cleared,
        "sha256:input",
    );
    run.stage = Stage::S6ClosureCensus;
    run.anim_evidence = Some(AnimEvidence {
        session_record_digest: "sha256:session".to_owned(),
        clip_digests: vec!["sha256:clip".to_owned()],
        runner: AnimRunner::NativeLinux,
    });
    run.census.anatomy_parameters = AnatomyParameterCensus {
        parameters: vec![
            param("height_scale", ClassState::Adapted),
            param("shoulder_width", ClassState::Adapted),
        ],
        couplings: Vec::new(),
    };
    for class in CharacterClass::MANDATORY {
        let handoff = handoff_for(&class);
        run.census
            .set(class, rec(ClassState::Adapted, Some(handoff)));
    }
    run
}

#[test]
fn fully_reconciled_character_run_closes_with_zero_residual() {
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
fn bulk_reconciliation_of_one_class_cannot_close_a_character() {
    // The bulk-bypass adversarial case: one class reconciled (the
    // closest thing this census has to "the character, in bulk"),
    // the rest unseen. There is no generic bucket to hide behind;
    // closure must refuse and the residual must name the rest.
    let mut run = fully_reconciled_run();
    for class in CharacterClass::MANDATORY {
        if class != CharacterClass::MeshGeometry {
            run.census
                .set(class, CharacterClassRecord::unseen(Stage::S3Adaptation));
        }
    }
    let decision = run.close();
    assert!(!decision.is_allow());
    assert_ne!(run.state, RunState::Closed);
    let report = run.report();
    assert!(report.contains("Residual: 8 unreconciled"), "{report}");
    for class in CharacterClass::MANDATORY {
        if class != CharacterClass::MeshGeometry {
            assert!(
                report.contains(&class.name()),
                "{report} missing {}",
                class.name()
            );
        }
    }
}

#[test]
fn empty_census_is_missing_every_mandatory_class() {
    let census = CharacterCensus::default();
    assert_eq!(
        census.missing_mandatory().len(),
        CharacterClass::MANDATORY.len()
    );
    assert_eq!(CharacterClass::MANDATORY.len(), 9);
}

#[test]
fn morph_set_without_a_handoff_is_refused() {
    let mut run = fully_reconciled_run();
    run.census.set(
        CharacterClass::MorphsBlendshapes,
        rec(ClassState::Adapted, None),
    );
    match decide_character_closure(&run) {
        CharacterGateDecision::Refuse { reasons } => assert!(
            reasons.iter().any(|r| matches!(
                r,
                CharacterGateRefusal::ClassMissingHandoff {
                    class: CharacterClass::MorphsBlendshapes
                }
            )),
            "{reasons:?}"
        ),
        CharacterGateDecision::Allow => panic!("must refuse"),
    }
}

#[test]
fn morph_set_with_a_wrong_kind_handoff_is_refused() {
    let mut run = fully_reconciled_run();
    run.census.set(
        CharacterClass::MorphsBlendshapes,
        rec(
            ClassState::Adapted,
            Some(CharacterHandoff::PhysicsTooling {
                surface: "torogao".to_owned(),
            }),
        ),
    );
    assert!(!decide_character_closure(&run).is_allow());
}

#[test]
fn anatomy_class_with_empty_parameter_census_is_refused() {
    // The bulk bypass in miniature: the class marked adapted while
    // not one parameter was enumerated.
    let mut run = fully_reconciled_run();
    run.census.anatomy_parameters = AnatomyParameterCensus::new();
    match decide_character_closure(&run) {
        CharacterGateDecision::Refuse { reasons } => assert!(
            reasons
                .iter()
                .any(|r| matches!(r, CharacterGateRefusal::AnatomyParameterCensusEmpty)),
            "{reasons:?}"
        ),
        CharacterGateDecision::Allow => panic!("must refuse"),
    }
}

#[test]
fn anatomy_class_with_an_unreconciled_parameter_is_refused() {
    let mut run = fully_reconciled_run();
    run.census.anatomy_parameters.parameters[1].state = ClassState::Verified;
    match decide_character_closure(&run) {
        CharacterGateDecision::Refuse { reasons } => assert!(
            reasons.iter().any(|r| matches!(
                r,
                CharacterGateRefusal::AnatomyParameterUnreconciled { parameter } if parameter == "shoulder_width"
            )),
            "{reasons:?}"
        ),
        CharacterGateDecision::Allow => panic!("must refuse"),
    }
}

#[test]
fn stills_or_replay_animation_evidence_never_closes() {
    for runner in [
        AnimRunner::StillsOnly,
        AnimRunner::ExternalViewer,
        AnimRunner::HarnessReplay,
    ] {
        let mut run = fully_reconciled_run();
        run.anim_evidence = Some(AnimEvidence {
            session_record_digest: "sha256:s".to_owned(),
            clip_digests: vec!["sha256:c".to_owned()],
            runner,
        });
        assert!(
            !run.close().is_allow(),
            "{runner:?} must not close a character run"
        );
    }
    // Native runner but no clips is still not animation evidence.
    let mut run = fully_reconciled_run();
    run.anim_evidence = Some(AnimEvidence {
        session_record_digest: "sha256:s".to_owned(),
        clip_digests: Vec::new(),
        runner: AnimRunner::NativeLinux,
    });
    assert!(!run.close().is_allow());
}

#[test]
fn uncleared_subjects_cannot_progress_and_excluded_cannot_enqueue() {
    // Engineering tests of the gate machinery itself (the programme's
    // subjects are enqueued Cleared under the Owner's 2026-12-20 §3
    // ruling; the gate remains fail-closed by construction).
    let mut run = CharacterRun::new(
        "char-u",
        "T",
        CharacterSubject::GameExtracted {
            source_title: "T".to_owned(),
        },
        Clearance::Undetermined,
        "sha256:i",
    );
    assert!(!run.advance().is_allow());
    for clearance in [Clearance::Excluded, Clearance::NeverTouch] {
        let r = CharacterRun::new(
            "char-x",
            "T",
            CharacterSubject::MeshRigPackage {
                package: "p".to_owned(),
            },
            clearance,
            "sha256:i",
        );
        assert!(!r.can_enqueue(), "{clearance:?} must not enqueue");
    }
}

#[test]
fn exclusion_without_owner_ruling_is_refused() {
    let mut run = fully_reconciled_run();
    run.census
        .set(CharacterClass::Hair, rec(ClassState::Excluded, None));
    assert!(!decide_character_closure(&run).is_allow());
    // With a ruling id, the exclusion reconciles.
    let mut record = rec(ClassState::Excluded, None);
    record.owner_ruling_id = Some("owner-ruling-2026-12-20".to_owned());
    run.census.set(CharacterClass::Hair, record);
    assert!(decide_character_closure(&run).is_allow());
}

#[test]
fn subclass_inherits_parent_handoff_kinds() {
    // Pax Ruling 1, applied from birth in this profile: an
    // expression subclass reconciled through a physics surface is
    // the wrong kind, not merely a missing hand-off.
    let subclass = CharacterClass::Custom("expression_sets.ahegao".to_owned());
    assert_eq!(subclass.parent(), Some(CharacterClass::ExpressionSets));
    assert!(subclass.requires_handoff());
    let mut run = fully_reconciled_run();
    run.census.set(
        subclass.clone(),
        rec(
            ClassState::Adapted,
            Some(CharacterHandoff::PhysicsTooling {
                surface: "torogao".to_owned(),
            }),
        ),
    );
    assert!(!decide_character_closure(&run).is_allow());
    run.census.set(
        subclass,
        rec(
            ClassState::Adapted,
            Some(CharacterHandoff::ExpressionTooling {
                surface: "torogao".to_owned(),
            }),
        ),
    );
    assert!(run.close().is_allow());
}

#[test]
fn unrelated_custom_class_demands_no_handoff() {
    let class = CharacterClass::Custom("props.wardrobe_extra".to_owned());
    assert_eq!(class.parent(), None);
    assert!(!class.requires_handoff());
    let mut run = fully_reconciled_run();
    run.census.set(class, rec(ClassState::Adapted, None));
    assert!(run.close().is_allow());
}

#[test]
fn adaptation_stage_exit_gates_on_its_scope() {
    let mut run = CharacterRun::new(
        "char-s",
        "T",
        CharacterSubject::CreationSystemOutput {
            system: "example-creator".to_owned(),
        },
        Clearance::Cleared,
        "sha256:i",
    );
    // C0 exit: clearance + mandatory presence + no defects — allowed
    // even with all classes unseen (they are scoped to C3).
    assert!(run.advance().is_allow());
    run.stage = Stage::S3Adaptation;
    assert!(
        !run.advance().is_allow(),
        "C3 exit must refuse unseen classes"
    );
}

#[test]
fn input_hash_drift_blocks_character_stage_exit() {
    let mut run = CharacterRun::new(
        "char-d",
        "T",
        CharacterSubject::MeshRigPackage {
            package: "p".to_owned(),
        },
        Clearance::Cleared,
        "sha256:a",
    );
    run.observed_input_digest = Some("sha256:b".to_owned());
    assert!(!decide_character_stage_exit(&run, Stage::S0IntakeCensus).is_allow());
}

#[test]
fn humanoit_shaped_anatomy_census_reconciles_and_closes() {
    // The humanoit fold: parameters in humanoit's own shape (height
    // in cm over a neutral; proportion sliders as offsets), the
    // analytic coupling guards carried as census data, and the
    // ADAPTATION-MAP's contour family riding as a subclass of
    // anatomy_parameters under kind inheritance.
    let mut run = fully_reconciled_run();
    run.census.anatomy_parameters = AnatomyParameterCensus {
        parameters: vec![
            ParameterRecord {
                parameter: AnatomyParameter {
                    name: "height".to_owned(),
                    kind: AnatomyParameterKind::Scalar,
                    range: Some((145.0, 210.0)),
                    neutral: Some(173.0),
                },
                state: ClassState::Adapted,
                evidence_digests: vec!["sha256:height".to_owned()],
            },
            ParameterRecord {
                parameter: AnatomyParameter {
                    name: "fullness".to_owned(),
                    kind: AnatomyParameterKind::Scalar,
                    range: Some((-100.0, 100.0)),
                    neutral: Some(0.0),
                },
                state: ClassState::Adapted,
                evidence_digests: vec!["sha256:fullness".to_owned()],
            },
        ],
        couplings: vec![AnatomyCoupling {
            name: "socket_protection".to_owned(),
            parameters: vec!["chest".to_owned(), "shoulders".to_owned()],
            rule: "clavicle compression eased on broad rib cages".to_owned(),
        }],
    };
    let contours = CharacterClass::Custom("anatomy_parameters.contours".to_owned());
    assert_eq!(contours.parent(), Some(CharacterClass::AnatomyParameters));
    run.census.set(
        contours,
        rec(
            ClassState::Adapted,
            Some(CharacterHandoff::ParametricFactory {
                home: "torogao".to_owned(),
            }),
        ),
    );
    assert!(run.close().is_allow());
}

#[test]
fn no_character_report_claims_complete_without_the_residual_line() {
    let run = CharacterRun::new(
        "char-r",
        "T",
        CharacterSubject::AnatomySkillOutput {
            skill_id: "SK-0000".to_owned(),
        },
        Clearance::Cleared,
        "sha256:i",
    );
    let report = run.report();
    assert!(report.contains("not complete"), "{report}");
    assert!(report.contains("Residual:"), "{report}");
    assert!(
        report.contains(character_stage_label(Stage::S0IntakeCensus)),
        "{report}"
    );
}
