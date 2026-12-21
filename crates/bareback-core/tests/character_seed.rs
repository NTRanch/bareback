//! Seed-governance tests for the character profile (design note
//! §9.2, ruled 2026-12-20): the anatomy census is constructed
//! against the versioned seed list in `docs/character-parameters.md`,
//! the gates refuse anything outside that vocabulary, and the doc
//! and the code copy of the list cannot drift silently.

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

/// A run whose every class is reconciled, carrying a fully
/// reconciled seeded anatomy census over `families`.
fn seeded_run(families: &[&str]) -> CharacterRun {
    let mut run = CharacterRun::new(
        "char-seed",
        "Seeded",
        CharacterSubject::MeshRigPackage {
            package: "seeded.pkg".to_owned(),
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
    let mut anatomy = AnatomyParameterCensus::seeded(families);
    for record in &mut anatomy.parameters {
        record.state = ClassState::Adapted;
        record.evidence_digests = vec!["sha256:param".to_owned()];
    }
    run.census.anatomy_parameters = anatomy;
    for class in CharacterClass::MANDATORY {
        let handoff = handoff_for(&class);
        run.census
            .set(class, rec(ClassState::Adapted, Some(handoff)));
    }
    run
}

fn refusal_reasons(run: &CharacterRun) -> Vec<CharacterGateRefusal> {
    match decide_character_closure(run) {
        CharacterGateDecision::Refuse { reasons } => reasons,
        CharacterGateDecision::Allow => panic!("must refuse"),
    }
}

// ---- Validation -------------------------------------------------

#[test]
fn seeded_census_covers_each_family_in_full() {
    let count = |families: &[&str]| AnatomyParameterCensus::seeded(families).parameters.len();
    assert_eq!(count(&["momentum"]), 29);
    assert_eq!(count(&["pb"]), 21);
    assert_eq!(count(&["moondeep"]), 44);
    assert_eq!(count(&["neckfit"]), 2);
    assert_eq!(count(&["lana_dials"]), 2);
    assert_eq!(
        count(&["momentum", "pb", "moondeep", "neckfit", "lana_dials"]),
        ANATOMY_SEED_PARAMETERS.len()
    );
    // Couplings seed only when every parameter they couple is
    // seeded alongside them.
    let momentum = AnatomyParameterCensus::seeded(&["momentum"]);
    assert_eq!(momentum.couplings.len(), 4);
    let pb = AnatomyParameterCensus::seeded(&["pb"]);
    assert_eq!(pb.couplings.len(), 2);
    assert!(
        pb.couplings
            .iter()
            .any(|c| c.name == "pelvis_hub_composition")
    );
    let moondeep = AnatomyParameterCensus::seeded(&["moondeep"]);
    assert_eq!(moondeep.couplings.len(), 0);
    // An unknown family seeds nothing — visibly, not silently
    // half a vocabulary.
    assert!(AnatomyParameterCensus::seeded(&["no_such_family"]).is_empty());
}

#[test]
fn seeded_records_carry_the_seed_shapes() {
    let census = AnatomyParameterCensus::seeded(&["momentum", "pb", "moondeep"]);
    for record in &census.parameters {
        let seed = anatomy_seed_parameter(&record.parameter.name)
            .expect("every seeded record is in the vocabulary");
        assert_eq!(record.parameter.kind, seed.kind, "{}", seed.name);
        assert_eq!(record.parameter.range, seed.range, "{}", seed.name);
        assert_eq!(record.parameter.neutral, seed.neutral, "{}", seed.name);
        assert!(!record.is_reconciled(), "seeded records start unreconciled");
    }
}

#[test]
fn fully_seeded_multi_family_run_closes() {
    let mut run = seeded_run(&["momentum", "moondeep"]);
    let decision = run.close();
    assert!(decision.is_allow(), "{decision:?}");
    assert_eq!(run.state, RunState::Closed);
}

#[test]
fn unclaimed_families_are_not_demanded() {
    // A census claiming only the pb family owes the pb family in
    // full — and nothing of momentum/moondeep/neckfit/lana_dials.
    let mut run = seeded_run(&["pb"]);
    assert!(run.close().is_allow());
}

// ---- Adversarial ------------------------------------------------

#[test]
fn unknown_parameter_is_refused_by_name() {
    let mut run = seeded_run(&["pb"]);
    run.census.anatomy_parameters.add(ParameterRecord {
        parameter: AnatomyParameter {
            name: "torso_depth_ratio".to_owned(),
            kind: AnatomyParameterKind::UnitInterval,
            range: Some((0.0, 1.0)),
            neutral: Some(0.5),
        },
        state: ClassState::Adapted,
        evidence_digests: vec!["sha256:param".to_owned()],
    });
    let reasons = refusal_reasons(&run);
    assert!(
        reasons.iter().any(|r| matches!(
            r,
            CharacterGateRefusal::AnatomyParameterUnknown { parameter } if parameter == "torso_depth_ratio"
        )),
        "{reasons:?}"
    );
    // The same defect refuses a stage exit, not only closure.
    assert!(!decide_character_stage_exit(&run, Stage::S6ClosureCensus).is_allow());
}

#[test]
fn seed_parameter_with_a_contradicting_shape_is_refused() {
    // The name is in the vocabulary; the shape is not the seed's.
    // `height` is a scalar over 145..210 with neutral 173 — a
    // unit-interval reading of it is a different parameter wearing
    // a seed name.
    let mut run = seeded_run(&["momentum"]);
    let height = run
        .census
        .anatomy_parameters
        .parameters
        .iter_mut()
        .find(|r| r.parameter.name == "height")
        .expect("seeded momentum census carries height");
    height.parameter.kind = AnatomyParameterKind::UnitInterval;
    height.parameter.range = Some((0.0, 1.0));
    height.parameter.neutral = Some(0.5);
    let reasons = refusal_reasons(&run);
    assert!(
        reasons.iter().any(|r| matches!(
            r,
            CharacterGateRefusal::AnatomyParameterSeedMismatch { parameter } if parameter == "height"
        )),
        "{reasons:?}"
    );
}

#[test]
fn missing_seed_parameter_of_a_claimed_family_blocks_closure() {
    let mut run = seeded_run(&["momentum", "moondeep"]);
    run.census
        .anatomy_parameters
        .parameters
        .retain(|r| r.parameter.name != "moondeep.bust_param.amp_canon");
    let reasons = refusal_reasons(&run);
    assert!(
        reasons.iter().any(|r| matches!(
            r,
            CharacterGateRefusal::AnatomyParameterMissing { parameter } if parameter == "moondeep.bust_param.amp_canon"
        )),
        "{reasons:?}"
    );
    assert_ne!(run.state, RunState::Closed);
}

#[test]
fn unknown_coupling_is_refused_by_name() {
    let mut run = seeded_run(&["momentum"]);
    run.census
        .anatomy_parameters
        .couplings
        .push(AnatomyCoupling {
            name: "invented_guard".to_owned(),
            parameters: vec!["shoulders".to_owned()],
            rule: "made up for this test".to_owned(),
        });
    let reasons = refusal_reasons(&run);
    assert!(
        reasons.iter().any(|r| matches!(
            r,
            CharacterGateRefusal::AnatomyCouplingUnknown { coupling } if coupling == "invented_guard"
        )),
        "{reasons:?}"
    );
}

#[test]
fn coupling_over_an_unknown_parameter_is_refused() {
    let mut run = seeded_run(&["momentum"]);
    run.census
        .anatomy_parameters
        .couplings
        .push(AnatomyCoupling {
            name: "socket_protection".to_owned(),
            parameters: vec!["shoulders".to_owned(), "not_a_parameter".to_owned()],
            rule: "a seed coupling name stretched over a non-seed parameter".to_owned(),
        });
    let reasons = refusal_reasons(&run);
    assert!(
        reasons.iter().any(|r| matches!(
            r,
            CharacterGateRefusal::AnatomyParameterUnknown { parameter } if parameter == "not_a_parameter"
        )),
        "{reasons:?}"
    );
}

// ---- Doc <-> code consistency ------------------------------------

struct DocParameter {
    name: String,
    family: String,
    kind: AnatomyParameterKind,
    range: Option<(f64, f64)>,
    neutral: Option<f64>,
}

fn parse_number(cell: &str) -> Option<f64> {
    if cell == "—" {
        None
    } else {
        Some(cell.parse().expect("seed doc numeric cell parses"))
    }
}

fn parse_range(cell: &str) -> Option<(f64, f64)> {
    if cell == "—" {
        None
    } else {
        let (lo, hi) = cell.split_once("..").expect("range cell is min..max");
        Some((
            lo.parse().expect("range min parses"),
            hi.parse().expect("range max parses"),
        ))
    }
}

fn parse_kind(cell: &str) -> AnatomyParameterKind {
    match cell {
        "scalar" => AnatomyParameterKind::Scalar,
        "unit_interval" => AnatomyParameterKind::UnitInterval,
        "categorical" => AnatomyParameterKind::Categorical,
        "vector" => AnatomyParameterKind::Vector,
        "curve" => AnatomyParameterKind::Curve,
        other => panic!("unknown kind in seed doc: {other}"),
    }
}

fn read_doc_seed() -> (Vec<DocParameter>, Vec<(String, Vec<String>)>) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/character-parameters.md"
    );
    let text =
        std::fs::read_to_string(path).expect("seed doc exists at docs/character-parameters.md");
    let mut section = "";
    let mut parameters = Vec::new();
    let mut couplings = Vec::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            section = heading;
            continue;
        }
        if !line.starts_with("| ") || line.contains("---") {
            continue;
        }
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.first() == Some(&"name") {
            continue;
        }
        match section {
            "Seed parameters" => {
                assert_eq!(cells.len(), 6, "parameter row shape: {line}");
                parameters.push(DocParameter {
                    name: cells[0].to_owned(),
                    family: cells[1].to_owned(),
                    kind: parse_kind(cells[2]),
                    range: parse_range(cells[3]),
                    neutral: parse_number(cells[4]),
                });
            }
            "Seed couplings" => {
                assert_eq!(cells.len(), 3, "coupling row shape: {line}");
                couplings.push((
                    cells[0].to_owned(),
                    cells[1].split(',').map(|p| p.trim().to_owned()).collect(),
                ));
            }
            _ => {}
        }
    }
    (parameters, couplings)
}

#[test]
fn doc_and_code_seed_lists_agree() {
    let (doc_parameters, doc_couplings) = read_doc_seed();
    assert_eq!(
        doc_parameters.len(),
        ANATOMY_SEED_PARAMETERS.len(),
        "doc and code seed lists differ in length — change both in the same act"
    );
    for doc in &doc_parameters {
        let seed = anatomy_seed_parameter(&doc.name)
            .unwrap_or_else(|| panic!("doc parameter {} is missing from the code seed", doc.name));
        assert_eq!(seed.family, doc.family, "{}", doc.name);
        assert_eq!(seed.kind, doc.kind, "{}", doc.name);
        assert_eq!(seed.range, doc.range, "{}", doc.name);
        assert_eq!(seed.neutral, doc.neutral, "{}", doc.name);
    }
    assert_eq!(doc_couplings.len(), ANATOMY_SEED_COUPLINGS.len());
    for (name, parameters) in &doc_couplings {
        let seed = ANATOMY_SEED_COUPLINGS
            .iter()
            .find(|c| c.name == name)
            .unwrap_or_else(|| panic!("doc coupling {name} is missing from the code seed"));
        let mut doc_params = parameters.clone();
        let mut seed_params: Vec<String> =
            seed.parameters.iter().map(|p| (*p).to_owned()).collect();
        doc_params.sort();
        seed_params.sort();
        assert_eq!(doc_params, seed_params, "coupling {name}");
    }
}
