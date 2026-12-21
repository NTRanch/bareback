//! The character-creation profile: a first-class bareback run type
//! whose subject is a 3D character rather than a game (Owner
//! commission, 2026-12-20). Design of record: hatch
//! `~/workspace/re-harness-20261220/CHARACTER-PROFILE-DESIGN.md`.
//!
//! The profile mirrors the game spine's discipline exactly: the only
//! stage-transition paths are [`CharacterRun::advance`] /
//! [`CharacterRun::close`], both consult the pure gates in this
//! module, and every report string is produced by
//! [`CharacterRun::report`], which always emits the mechanical
//! residual line in the same breath as any status claim.
//!
//! Coupling (Owner, 2026-12-20): this profile is built WITH the
//! humanoit RE adaptation. Humanoit's anatomy mechanisms, as
//! grill-intaked and re-authored for the Rust stack by the humanoit
//! lane, are the primary source for the anatomy parameter model
//! below. The parameter census is run-supplied data; its shape and
//! seeded families derive from the humanoit lane's ADAPTATION-MAP
//! (hatch `~/workspace/humanoit-re-20261220/ADAPTATION-MAP.md`,
//! landed during this build): parameters carry ranges and neutrals
//! (humanoit's friendly sliders are offsets over a neutral, mapped
//! onto a statistical basis), coupled-constraint guards ride the
//! census as named data (its analytic couplings: socket protection,
//! foot counter-translation, pose-layer clearance), and the MAP's
//! per-region classes ride as `Custom` subclasses of the nine named
//! classes (families tabulated in `docs/character-profile.md`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

use crate::{ClassState, Clearance, RunState, Stage};

/// What a character run's subject is, by intake form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterSubject {
    /// Character data extracted from a game; the source title's §3
    /// clearance governs the run.
    GameExtracted { source_title: String },
    /// Output of a character-creation / customisation system or
    /// generator.
    CreationSystemOutput { system: String },
    /// A mesh/rig package artefact taken in as one unit.
    MeshRigPackage { package: String },
    /// Output of an anatomy / character skill or generator (the
    /// humanoit-adapted Rust skill's output lands here).
    AnatomySkillOutput { skill_id: String },
}

/// The character-flavoured label for a spine stage (design note §2).
#[must_use]
pub fn character_stage_label(stage: Stage) -> &'static str {
    match stage {
        Stage::S0IntakeCensus => "C0 character intake census",
        Stage::S1Extraction => "C1 character extraction",
        Stage::S2Verification => "C2 character verification",
        Stage::S3Adaptation => "C3 character adaptation",
        Stage::S4CleanRoomBuild => "C4 clean-room character rebuild",
        Stage::S5PlayGate => "C5 animation gate",
        Stage::S6ClosureCensus => "C6 character closure census",
    }
}

/// A named artefact class of a character. First-class by name: there
/// is deliberately no generic bucket in this census, so no class can
/// be reconciled "in bulk" through another.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterClass {
    /// Mesh geometry: topology and vertex payloads as geometry.
    MeshGeometry,
    /// Skeleton hierarchy, bone transforms, skinning binding.
    SkeletonRig,
    /// Morph targets / blendshapes, by name, with parameter bindings.
    MorphsBlendshapes,
    /// Anatomy parameter sets — the humanoit-derived parameter
    /// census (see [`AnatomyParameterCensus`]).
    AnatomyParameters,
    /// Skin and material definitions, texture bindings.
    SkinMaterials,
    /// Hair geometry/cards, hair materials, hair physics bindings.
    Hair,
    /// Springs/jiggle parameter sets + behaviour specs bound to
    /// this character.
    CharacterPhysics,
    /// Expression sets incl. the game taxonomy's expression classes
    /// (ahegao / orgasm states): targets/frames plus driving logic.
    ExpressionSets,
    /// Animation data bound to the character: clips, curves,
    /// rig-bound motion.
    CharacterAnimation,
    /// A subclass of a named class, `<class>.<aspect>` (or an
    /// unrelated extension class).
    Custom(String),
}

impl CharacterClass {
    /// The classes every character census must carry, by name.
    pub const MANDATORY: [CharacterClass; 9] = [
        CharacterClass::MeshGeometry,
        CharacterClass::SkeletonRig,
        CharacterClass::MorphsBlendshapes,
        CharacterClass::AnatomyParameters,
        CharacterClass::SkinMaterials,
        CharacterClass::Hair,
        CharacterClass::CharacterPhysics,
        CharacterClass::ExpressionSets,
        CharacterClass::CharacterAnimation,
    ];

    #[must_use]
    pub fn name(&self) -> String {
        match self {
            CharacterClass::MeshGeometry => "mesh_geometry".to_owned(),
            CharacterClass::SkeletonRig => "skeleton_rig".to_owned(),
            CharacterClass::MorphsBlendshapes => "morphs_blendshapes".to_owned(),
            CharacterClass::AnatomyParameters => "anatomy_parameters".to_owned(),
            CharacterClass::SkinMaterials => "skin_materials".to_owned(),
            CharacterClass::Hair => "hair".to_owned(),
            CharacterClass::CharacterPhysics => "character_physics".to_owned(),
            CharacterClass::ExpressionSets => "expression_sets".to_owned(),
            CharacterClass::CharacterAnimation => "character_animation".to_owned(),
            CharacterClass::Custom(s) => s.clone(),
        }
    }

    /// The named class this class effectively is, for hand-off
    /// discipline: itself for named classes; for a `Custom` subclass,
    /// the named parent it derives from (equal, or `<name>.` /
    /// `<name>_` prefixed — the rung-table convention), if any.
    #[must_use]
    pub fn parent(&self) -> Option<CharacterClass> {
        match self {
            CharacterClass::Custom(name) => {
                let mut best: Option<CharacterClass> = None;
                for parent in CharacterClass::MANDATORY {
                    let parent_name = parent.name();
                    if name == &parent_name
                        || name.starts_with(&format!("{parent_name}."))
                        || name.starts_with(&format!("{parent_name}_"))
                    {
                        let longer = best
                            .as_ref()
                            .is_none_or(|b| parent_name.len() > b.name().len());
                        if longer {
                            best = Some(parent);
                        }
                    }
                }
                best
            }
            other => Some(other.clone()),
        }
    }

    /// Whether a reconciled record of this class requires an
    /// admissible hand-off. Every named class does — the character
    /// census has no generic bucket to reconcile through — and a
    /// `Custom` subclass of a named class inherits the requirement
    /// (and, via [`CharacterHandoff::fits`], the parent's admissible
    /// kinds: Pax Ruling 1, applied from birth in this profile).
    #[must_use]
    pub fn requires_handoff(&self) -> bool {
        self.parent().is_some()
    }
}

/// Where a reconciled character class was handed off at adaptation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterHandoff {
    /// The parametric character factory (torogao/meister pattern).
    ParametricFactory { home: String },
    /// Torogao / meister character tooling.
    CharacterTooling { engine: String },
    /// A rig tooling surface (skeleton, skinning binding).
    RigTooling { surface: String },
    /// A morph/blendshape tooling surface.
    MorphTooling { surface: String },
    /// A material tooling surface (skin, materials, hair shading).
    MaterialTooling { surface: String },
    /// A physics tooling surface (springs/jiggle parameter sets +
    /// behaviour specs; hair physics bindings).
    PhysicsTooling { surface: String },
    /// An expression tooling surface (sets + driving state logic).
    ExpressionTooling { surface: String },
    /// An engine's animation tooling (rig/curve data).
    AnimationTooling { engine: String },
    /// A registered skill produced from the class.
    Skill { skill_id: String },
    /// An MCP update proposal filed to the owning programme, with
    /// evidence. Bareback never silently rewrites another
    /// programme's tools; a proposal is the hand-off.
    McpUpdateProposal { programme: String },
}

impl CharacterHandoff {
    /// Whether this target is an admissible hand-off for the class.
    /// A `Custom` subclass is judged by its parent's kinds (kind
    /// inheritance); an unrelated `Custom` class admits any target.
    #[must_use]
    pub fn fits(&self, class: &CharacterClass) -> bool {
        let via_skill_or_proposal = matches!(
            self,
            CharacterHandoff::Skill { .. } | CharacterHandoff::McpUpdateProposal { .. }
        );
        let Some(effective) = class.parent() else {
            return true;
        };
        match effective {
            CharacterClass::MeshGeometry => {
                via_skill_or_proposal
                    || matches!(
                        self,
                        CharacterHandoff::ParametricFactory { .. }
                            | CharacterHandoff::CharacterTooling { .. }
                    )
            }
            CharacterClass::SkeletonRig => {
                via_skill_or_proposal
                    || matches!(
                        self,
                        CharacterHandoff::RigTooling { .. }
                            | CharacterHandoff::ParametricFactory { .. }
                            | CharacterHandoff::CharacterTooling { .. }
                    )
            }
            CharacterClass::MorphsBlendshapes => {
                via_skill_or_proposal
                    || matches!(
                        self,
                        CharacterHandoff::MorphTooling { .. }
                            | CharacterHandoff::ParametricFactory { .. }
                    )
            }
            CharacterClass::AnatomyParameters => {
                via_skill_or_proposal
                    || matches!(
                        self,
                        CharacterHandoff::ParametricFactory { .. }
                            | CharacterHandoff::CharacterTooling { .. }
                    )
            }
            CharacterClass::SkinMaterials => {
                via_skill_or_proposal
                    || matches!(
                        self,
                        CharacterHandoff::MaterialTooling { .. }
                            | CharacterHandoff::ParametricFactory { .. }
                    )
            }
            CharacterClass::Hair => {
                via_skill_or_proposal
                    || matches!(
                        self,
                        CharacterHandoff::ParametricFactory { .. }
                            | CharacterHandoff::CharacterTooling { .. }
                            | CharacterHandoff::MaterialTooling { .. }
                            | CharacterHandoff::PhysicsTooling { .. }
                    )
            }
            CharacterClass::CharacterPhysics => {
                via_skill_or_proposal || matches!(self, CharacterHandoff::PhysicsTooling { .. })
            }
            CharacterClass::ExpressionSets => {
                via_skill_or_proposal
                    || matches!(
                        self,
                        CharacterHandoff::ExpressionTooling { .. }
                            | CharacterHandoff::ParametricFactory { .. }
                    )
            }
            CharacterClass::CharacterAnimation => {
                via_skill_or_proposal
                    || matches!(
                        self,
                        CharacterHandoff::AnimationTooling { .. }
                            | CharacterHandoff::CharacterTooling { .. }
                    )
            }
            CharacterClass::Custom(_) => true,
        }
    }
}

/// The kind of an anatomy parameter, in the vocabulary the
/// humanoit-adapted skill's procedures produce and consume.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnatomyParameterKind {
    Scalar,
    UnitInterval,
    Categorical,
    Vector,
    Curve,
}

/// One anatomy parameter, as enumerated by a run's parameter census.
/// `range` / `neutral` carry the humanoit shape: a friendly parameter
/// is an offset over a neutral value inside a stated range (its
/// height is in cm, 145–210, neutral 173; its proportion sliders
/// are −100…+100, neutral 0), mapped onto the body's basis by the
/// owning factory — the census records the vocabulary, the factory
/// owns the mapping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnatomyParameter {
    pub name: String,
    pub kind: AnatomyParameterKind,
    #[serde(default)]
    pub range: Option<(f64, f64)>,
    #[serde(default)]
    pub neutral: Option<f64>,
}

/// A coupled-constraint guard between anatomy parameters, named as
/// census data. Humanoit's load-bearing pattern: friendly parameters
/// are NOT independent ranges — clavicle compression is eased
/// against rib-cage breadth so the shoulder socket cannot enter the
/// rib cage, foot length is counter-translated so the heel stays
/// planted, and pose clearance (arm room, thigh separation) is
/// computed in the pose layer from proportion parameters while bone
/// lengths stay fixed. The census carries the guards by name so an
/// anatomy set reconciled without them is visibly incomplete as a
/// *record*; evaluating them is the factory's work, not the gate's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnatomyCoupling {
    pub name: String,
    pub parameters: Vec<String>,
    pub rule: String,
}

/// One enumerated parameter with its reconciliation state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParameterRecord {
    pub parameter: AnatomyParameter,
    pub state: ClassState,
    #[serde(default)]
    pub evidence_digests: Vec<String>,
}

impl ParameterRecord {
    #[must_use]
    pub fn is_reconciled(&self) -> bool {
        self.state.is_reconciled()
    }
}

/// The per-run anatomy parameter census: the enumerated parameter
/// set the `AnatomyParameters` class must account for, one record
/// per parameter. Contents are run-supplied data, seeded from the
/// humanoit lane's parameter census when it lands (design note §6).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AnatomyParameterCensus {
    pub parameters: Vec<ParameterRecord>,
    /// Coupled-constraint guards over the enumerated parameters
    /// (humanoit-derived; see [`AnatomyCoupling`]).
    #[serde(default)]
    pub couplings: Vec<AnatomyCoupling>,
}

impl AnatomyParameterCensus {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, record: ParameterRecord) {
        self.parameters.push(record);
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.parameters.is_empty()
    }

    /// Names of enumerated parameters not yet reconciled.
    #[must_use]
    pub fn unreconciled_parameters(&self) -> Vec<String> {
        self.parameters
            .iter()
            .filter(|p| !p.is_reconciled())
            .map(|p| p.parameter.name.clone())
            .collect()
    }
}

/// One character census line: state, owning stage, evidence, and
/// (once reconciled) where the class went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterClassRecord {
    pub state: ClassState,
    pub scope_stage: Stage,
    #[serde(default)]
    pub evidence_digests: Vec<String>,
    #[serde(default)]
    pub handoff: Option<CharacterHandoff>,
    /// Required when `state == Excluded`.
    #[serde(default)]
    pub owner_ruling_id: Option<String>,
}

impl CharacterClassRecord {
    #[must_use]
    pub fn unseen(scope_stage: Stage) -> Self {
        Self {
            state: ClassState::Unseen,
            scope_stage,
            evidence_digests: Vec::new(),
            handoff: None,
            owner_ruling_id: None,
        }
    }

    #[must_use]
    pub fn is_reconciled(&self) -> bool {
        self.state.is_reconciled()
    }
}

/// The character census algebra: named classes with per-class
/// states, plus the anatomy parameter census.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CharacterCensus {
    pub classes: BTreeMap<CharacterClass, CharacterClassRecord>,
    #[serde(default)]
    pub anatomy_parameters: AnatomyParameterCensus,
}

impl CharacterCensus {
    /// A census carrying every mandatory character class as
    /// `Unseen`, scoped to the stage that reconciles them (C3,
    /// adaptation — the same scope discipline as the game census).
    #[must_use]
    pub fn standard() -> Self {
        let mut classes = BTreeMap::new();
        for class in CharacterClass::MANDATORY {
            classes.insert(class, CharacterClassRecord::unseen(Stage::S3Adaptation));
        }
        Self {
            classes,
            anatomy_parameters: AnatomyParameterCensus::new(),
        }
    }

    pub fn set(&mut self, class: CharacterClass, record: CharacterClassRecord) {
        self.classes.insert(class, record);
    }

    #[must_use]
    pub fn get(&self, class: &CharacterClass) -> Option<&CharacterClassRecord> {
        self.classes.get(class)
    }

    #[must_use]
    pub fn unreconciled_in_stage(&self, stage: Stage) -> Vec<CharacterClass> {
        self.classes
            .iter()
            .filter(|(_, r)| r.scope_stage == stage && !r.is_reconciled())
            .map(|(c, _)| c.clone())
            .collect()
    }

    #[must_use]
    pub fn unreconciled(&self) -> Vec<CharacterClass> {
        self.classes
            .iter()
            .filter(|(_, r)| !r.is_reconciled())
            .map(|(c, _)| c.clone())
            .collect()
    }

    /// Mandatory classes missing from the census entirely.
    #[must_use]
    pub fn missing_mandatory(&self) -> Vec<CharacterClass> {
        CharacterClass::MANDATORY
            .iter()
            .filter(|c| !self.classes.contains_key(*c))
            .cloned()
            .collect()
    }

    /// Structural defects that block reconciliation regardless of
    /// state: a reconciled class that requires a hand-off without an
    /// admissible one, an exclusion without an Owner ruling id, and
    /// the anatomy census defects (design note §6).
    #[must_use]
    pub fn structural_defects(&self) -> Vec<CharacterGateRefusal> {
        let mut out = Vec::new();
        for (class, record) in &self.classes {
            if record.state == ClassState::Excluded && record.owner_ruling_id.is_none() {
                out.push(CharacterGateRefusal::ExclusionWithoutRuling {
                    class: class.clone(),
                });
            }
            // Hand-off discipline binds the states that hand work
            // off (Adapted / Built). An Excluded class's disposition
            // is its Owner ruling, not a hand-off — demanding one
            // would make a ruled exclusion unclosable.
            if matches!(record.state, ClassState::Adapted | ClassState::Built)
                && class.requires_handoff()
            {
                match &record.handoff {
                    None => out.push(CharacterGateRefusal::ClassMissingHandoff {
                        class: class.clone(),
                    }),
                    Some(h) if !h.fits(class) => {
                        out.push(CharacterGateRefusal::ClassWrongHandoff {
                            class: class.clone(),
                        });
                    }
                    Some(_) => {}
                }
            }
            if matches!(record.state, ClassState::Adapted | ClassState::Built)
                && class.parent() == Some(CharacterClass::AnatomyParameters)
            {
                if self.anatomy_parameters.is_empty() {
                    out.push(CharacterGateRefusal::AnatomyParameterCensusEmpty);
                } else {
                    for parameter in self.anatomy_parameters.unreconciled_parameters() {
                        out.push(CharacterGateRefusal::AnatomyParameterUnreconciled { parameter });
                    }
                }
            }
        }
        out
    }

    /// The mechanical residual line: emitted with every status claim.
    #[must_use]
    pub fn residual_line(&self) -> String {
        let open = self.unreconciled();
        if open.is_empty() {
            "Residual: 0 unreconciled classes.".to_owned()
        } else {
            let names: Vec<String> = open.iter().map(CharacterClass::name).collect();
            format!(
                "Residual: {} unreconciled class(es): {}.",
                open.len(),
                names.join(", ")
            )
        }
    }
}

/// How the animation-gate evidence was produced. Only a native-Linux
/// session driving the rebuilt character through its rig counts;
/// stills are not animation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnimRunner {
    NativeLinux,
    StillsOnly,
    ExternalViewer,
    HarnessReplay,
}

/// Evidence attached at C5 (the animation gate).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnimEvidence {
    pub session_record_digest: String,
    pub clip_digests: Vec<String>,
    pub runner: AnimRunner,
}

/// A structured reason a character gate refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterGateRefusal {
    NotCleared {
        clearance: Clearance,
    },
    MissingMandatoryClass {
        class: CharacterClass,
    },
    UnreconciledClass {
        class: CharacterClass,
        state: ClassState,
    },
    ClassMissingHandoff {
        class: CharacterClass,
    },
    ClassWrongHandoff {
        class: CharacterClass,
    },
    ExclusionWithoutRuling {
        class: CharacterClass,
    },
    AnatomyParameterCensusEmpty,
    AnatomyParameterUnreconciled {
        parameter: String,
    },
    MissingAnimEvidence,
    AnimEvidenceNotNative,
    InputHashDrift,
    WrongStage {
        expected: Stage,
        actual: Stage,
    },
}

impl fmt::Display for CharacterGateRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CharacterGateRefusal::NotCleared { clearance } => {
                write!(
                    f,
                    "character subject is not CLEARED of record ({clearance:?})"
                )
            }
            CharacterGateRefusal::MissingMandatoryClass { class } => write!(
                f,
                "mandatory character class {} is missing from the census",
                class.name()
            ),
            CharacterGateRefusal::UnreconciledClass { class, state } => write!(
                f,
                "character class {} is unreconciled (state: {})",
                class.name(),
                state.label()
            ),
            CharacterGateRefusal::ClassMissingHandoff { class } => write!(
                f,
                "character class {} is reconciled without a named hand-off",
                class.name()
            ),
            CharacterGateRefusal::ClassWrongHandoff { class } => write!(
                f,
                "character class {} carries an inadmissible hand-off target",
                class.name()
            ),
            CharacterGateRefusal::ExclusionWithoutRuling { class } => write!(
                f,
                "character class {} is excluded without an Owner ruling id",
                class.name()
            ),
            CharacterGateRefusal::AnatomyParameterCensusEmpty => {
                f.write_str("anatomy_parameters is reconciled with an empty parameter census")
            }
            CharacterGateRefusal::AnatomyParameterUnreconciled { parameter } => write!(
                f,
                "anatomy parameter {parameter} is enumerated but unreconciled"
            ),
            CharacterGateRefusal::MissingAnimEvidence => {
                f.write_str("no animation-gate evidence attached")
            }
            CharacterGateRefusal::AnimEvidenceNotNative => f.write_str(
                "animation evidence was not produced by a native-Linux session \
                 driving the rebuilt character through its rig",
            ),
            CharacterGateRefusal::InputHashDrift => {
                f.write_str("the character artefact's input hashes drifted mid-run")
            }
            CharacterGateRefusal::WrongStage { expected, actual } => {
                write!(f, "stage mismatch: expected {expected}, run is at {actual}")
            }
        }
    }
}

/// The character gate's verdict. Pure and total.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterGateDecision {
    Allow,
    Refuse { reasons: Vec<CharacterGateRefusal> },
}

impl CharacterGateDecision {
    #[must_use]
    pub fn is_allow(&self) -> bool {
        matches!(self, CharacterGateDecision::Allow)
    }
}

/// One character's run through the profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterRun {
    pub id: String,
    pub name: String,
    pub subject: CharacterSubject,
    pub clearance: Clearance,
    pub state: RunState,
    pub stage: Stage,
    pub census: CharacterCensus,
    #[serde(default)]
    pub anim_evidence: Option<AnimEvidence>,
    /// SHA-256 manifest digest of the character artefact, taken at C0.
    pub input_manifest_digest: String,
    /// Re-observed digest; set when a mid-run check re-reads the input.
    #[serde(default)]
    pub observed_input_digest: Option<String>,
}

impl CharacterRun {
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        subject: CharacterSubject,
        clearance: Clearance,
        input_manifest_digest: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            subject,
            clearance,
            state: RunState::Queued,
            stage: Stage::S0IntakeCensus,
            census: CharacterCensus::standard(),
            anim_evidence: None,
            input_manifest_digest: input_manifest_digest.into(),
            observed_input_digest: None,
        }
    }

    #[must_use]
    pub fn can_enqueue(&self) -> bool {
        !matches!(self.clearance, Clearance::Excluded | Clearance::NeverTouch)
    }

    /// Advance one stage. The only stage-transition path; it
    /// consults [`decide_character_stage_exit`] and mutates only on
    /// `Allow`.
    pub fn advance(&mut self) -> CharacterGateDecision {
        let decision = decide_character_stage_exit(self, self.stage);
        if decision.is_allow() {
            if let Some(next) = self.stage.next() {
                self.stage = next;
                self.state = RunState::Running;
            }
        } else if let CharacterGateDecision::Refuse { .. } = decision {
            self.state = RunState::GateFailed { stage: self.stage };
        }
        decision
    }

    /// Close the run. The only closure path; consults
    /// [`decide_character_closure`] and mutates only on `Allow`.
    pub fn close(&mut self) -> CharacterGateDecision {
        let decision = decide_character_closure(self);
        if decision.is_allow() {
            self.state = RunState::Closed;
        } else {
            self.state = RunState::GateFailed {
                stage: Stage::S6ClosureCensus,
            };
        }
        decision
    }

    pub fn block(&mut self, blocker_id: impl Into<String>) {
        self.state = RunState::Blocked {
            blocker_id: blocker_id.into(),
        };
    }

    pub fn abort(&mut self) {
        self.state = RunState::Aborted;
    }

    /// The report generator. As with game runs, there is no code
    /// path in this module that claims completion without the
    /// mechanical residual line adjacent to it.
    #[must_use]
    pub fn report(&self) -> String {
        let residual = self.census.residual_line();
        if self.state == RunState::Closed {
            format!(
                "Character run {} ({}) is complete at closure. {}",
                self.id, self.name, residual
            )
        } else {
            format!(
                "Character run {} ({}) is not complete: state {:?}, stage {}. {}",
                self.id,
                self.name,
                self.state,
                character_stage_label(self.stage),
                residual
            )
        }
    }
}

fn anim_evidence_refusal(run: &CharacterRun) -> Option<CharacterGateRefusal> {
    match &run.anim_evidence {
        None => Some(CharacterGateRefusal::MissingAnimEvidence),
        Some(ev) if ev.runner != AnimRunner::NativeLinux || ev.clip_digests.is_empty() => {
            Some(CharacterGateRefusal::AnimEvidenceNotNative)
        }
        Some(_) => None,
    }
}

/// The pure stage-exit gate for character runs: total, fail-closed,
/// no ambient inputs.
#[must_use]
pub fn decide_character_stage_exit(run: &CharacterRun, stage: Stage) -> CharacterGateDecision {
    let mut reasons = Vec::new();
    if stage != run.stage {
        reasons.push(CharacterGateRefusal::WrongStage {
            expected: stage,
            actual: run.stage,
        });
    }
    if stage == Stage::S0IntakeCensus && run.clearance != Clearance::Cleared {
        reasons.push(CharacterGateRefusal::NotCleared {
            clearance: run.clearance,
        });
    }
    for class in run.census.missing_mandatory() {
        reasons.push(CharacterGateRefusal::MissingMandatoryClass { class });
    }
    reasons.extend(run.census.structural_defects());
    if let Some(observed) = &run.observed_input_digest
        && *observed != run.input_manifest_digest
    {
        reasons.push(CharacterGateRefusal::InputHashDrift);
    }
    for class in run.census.unreconciled_in_stage(stage) {
        if let Some(record) = run.census.get(&class) {
            reasons.push(CharacterGateRefusal::UnreconciledClass {
                class,
                state: record.state.clone(),
            });
        }
    }
    if stage == Stage::S5PlayGate
        && let Some(refusal) = anim_evidence_refusal(run)
    {
        reasons.push(refusal);
    }
    if reasons.is_empty() {
        CharacterGateDecision::Allow
    } else {
        CharacterGateDecision::Refuse { reasons }
    }
}

/// The pure closure gate for character runs: every class reconciled,
/// every structural rule satisfied, native animation evidence
/// attached.
#[must_use]
pub fn decide_character_closure(run: &CharacterRun) -> CharacterGateDecision {
    let mut reasons = Vec::new();
    if run.stage != Stage::S6ClosureCensus {
        reasons.push(CharacterGateRefusal::WrongStage {
            expected: Stage::S6ClosureCensus,
            actual: run.stage,
        });
    }
    if run.clearance != Clearance::Cleared {
        reasons.push(CharacterGateRefusal::NotCleared {
            clearance: run.clearance,
        });
    }
    for class in run.census.missing_mandatory() {
        reasons.push(CharacterGateRefusal::MissingMandatoryClass { class });
    }
    reasons.extend(run.census.structural_defects());
    for class in run.census.unreconciled() {
        if let Some(record) = run.census.get(&class) {
            reasons.push(CharacterGateRefusal::UnreconciledClass {
                class,
                state: record.state.clone(),
            });
        }
    }
    if let Some(refusal) = anim_evidence_refusal(run) {
        reasons.push(refusal);
    }
    if let Some(observed) = &run.observed_input_digest
        && *observed != run.input_manifest_digest
    {
        reasons.push(CharacterGateRefusal::InputHashDrift);
    }
    if reasons.is_empty() {
        CharacterGateDecision::Allow
    } else {
        CharacterGateDecision::Refuse { reasons }
    }
}
