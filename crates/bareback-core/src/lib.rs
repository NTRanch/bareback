//! Bareback core: the workflow state machine, the pure `decide()` gate,
//! and the census algebra. This crate performs no I/O.
//!
//! The completeness contract is enforced by construction: the only way
//! a run changes stage is [`Run::advance`] / [`Run::close`], both of
//! which consult [`decide_stage_exit`] / [`decide_closure`], and every
//! report string is produced by [`Run::report`], which always emits the
//! mechanical residual line in the same breath as any status claim.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

pub mod backlog;
pub mod character;
pub mod intake;

/// Workflow stages, in fixed order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    S0IntakeCensus,
    S1Extraction,
    S2Verification,
    S3Adaptation,
    S4CleanRoomBuild,
    S5PlayGate,
    S6ClosureCensus,
}

impl Stage {
    pub const ALL: [Stage; 7] = [
        Stage::S0IntakeCensus,
        Stage::S1Extraction,
        Stage::S2Verification,
        Stage::S3Adaptation,
        Stage::S4CleanRoomBuild,
        Stage::S5PlayGate,
        Stage::S6ClosureCensus,
    ];

    #[must_use]
    pub fn next(self) -> Option<Stage> {
        let idx = Self::ALL.iter().position(|s| *s == self)?;
        Self::ALL.get(idx + 1).copied()
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Stage::S0IntakeCensus => "S0 intake census",
            Stage::S1Extraction => "S1 extraction",
            Stage::S2Verification => "S2 verification",
            Stage::S3Adaptation => "S3 adaptation",
            Stage::S4CleanRoomBuild => "S4 clean-room build",
            Stage::S5PlayGate => "S5 play gate",
            Stage::S6ClosureCensus => "S6 closure census",
        }
    }
}

impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// §3 status of a title, as recorded at intake. Fail-closed: anything
/// other than `Cleared` cannot leave S0, and `Excluded` / `NeverTouch`
/// cannot be enqueued at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Clearance {
    Cleared,
    Undetermined,
    Excluded,
    NeverTouch,
}

/// A named artefact class of the original. The three NSFW content
/// classes are first-class variants (Owner addition, 2026-12-20):
/// they are never reconciled by reconciling generic buckets in bulk.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtefactClass {
    Code,
    Data,
    Assets,
    RuntimeSemantics,
    /// Sex-act animations, by name — never part of generic `Assets`.
    SexActAnimations,
    /// Voice/SFX/music tied to sex-act scenes — never part of generic
    /// `Data`/`Assets` audio bulk.
    SexActSound,
    /// State machines, interaction models, and progression/economy
    /// loops around sex-act scenes — never part of generic `Code`.
    SexActMechanics,
    /// Scene scripts/text — never folded into generic `Data`.
    SexDialogue,
    /// World/setting construction data and rules.
    WorldCreation,
    /// Character definitions and the character-creation/customisation
    /// system where a title has one.
    CharacterCreation,
    /// Soft-body physics parameters and behaviour, as parameter sets
    /// plus behaviour specs — not just mesh data.
    JigglePhysics,
    /// Ahegao / orgasm facial-expression states: rigs/frames plus the
    /// state logic that drives them.
    ExpressionSystems,
    /// Toy items and their interaction mechanics (item definitions
    /// plus interaction/animation/sound bindings).
    SexToyUse,
    /// Orgasm mechanics, vaginal sub-class (squirting behaviour is
    /// carried under this sub-class where the title models it).
    SexActMechanicsVaginalOrgasm,
    /// Orgasm mechanics, clitoral sub-class.
    SexActMechanicsClitoralOrgasm,
    /// Orgasm mechanics, breast sub-class, including milking
    /// (squirting behaviour is carried here where the title models it).
    SexActMechanicsBreastOrgasm,
    /// Orgasm mechanics, anal sub-class.
    SexActMechanicsAnalOrgasm,
    /// Successive-orgasm state chains: counters, thresholds, state
    /// transitions, and downstream effects (corruption / mind-break).
    SexActMechanicsSuccessiveOrgasmChains,
    /// Hypnosis/brainwashing mechanics: induction/control state
    /// machines and progression logic.
    HypnosisMechanics,
    /// Trance and post-hypnotic effect presentations: visual/audio
    /// effects, expression and behaviour states, trigger/response
    /// bindings.
    HypnosisEffects,
    /// Induction/control dialogue, where distinct from `SexDialogue`.
    HypnosisDialogue,
    /// Engine-family subclass from the versioned rung table.
    Custom(String),
}

impl ArtefactClass {
    /// The classes every title census must carry, by name.
    pub const MANDATORY: [ArtefactClass; 21] = [
        ArtefactClass::Code,
        ArtefactClass::Data,
        ArtefactClass::Assets,
        ArtefactClass::RuntimeSemantics,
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

    #[must_use]
    pub fn is_sex_content_class(&self) -> bool {
        match self {
            ArtefactClass::Code
            | ArtefactClass::Data
            | ArtefactClass::Assets
            | ArtefactClass::RuntimeSemantics => false,
            ArtefactClass::Custom(_) => self.taxonomy_parent().is_some(),
            _ => true,
        }
    }

    /// The named sex-content class a `Custom` subclass derives
    /// from, if any: the mandatory sex-content class whose name
    /// equals the subclass name or prefixes it (`<name>.` /
    /// `<name>_` joined). The longest matching parent name wins,
    /// so `sex_act_mechanics.orgasm.vaginal.<aspect>` resolves to
    /// the vaginal-orgasm sub-class, not to `sex_act_mechanics`
    /// itself. Generic-bucket parents (code / data / assets /
    /// runtime_semantics) never resolve: their subclasses stay
    /// generic. (Loop iteration 1 established the prefix rule;
    /// iteration 2 exposes the parent so hand-off *kinds* can
    /// inherit — Pax ruling 2026-12-20.)
    #[must_use]
    pub fn taxonomy_parent(&self) -> Option<ArtefactClass> {
        let ArtefactClass::Custom(name) = self else {
            return None;
        };
        ArtefactClass::MANDATORY
            .iter()
            .filter(|parent| {
                !matches!(
                    parent,
                    ArtefactClass::Code
                        | ArtefactClass::Data
                        | ArtefactClass::Assets
                        | ArtefactClass::RuntimeSemantics
                        | ArtefactClass::Custom(_)
                )
            })
            .filter(|parent| {
                let parent_name = parent.name();
                name == &parent_name
                    || name.starts_with(&format!("{parent_name}."))
                    || name.starts_with(&format!("{parent_name}_"))
            })
            .max_by_key(|parent| parent.name().len())
            .cloned()
    }

    /// Whether this class is one of the named mechanics sub-classes.
    #[must_use]
    pub fn is_mechanics_subclass(&self) -> bool {
        matches!(
            self,
            ArtefactClass::SexActMechanicsVaginalOrgasm
                | ArtefactClass::SexActMechanicsClitoralOrgasm
                | ArtefactClass::SexActMechanicsBreastOrgasm
                | ArtefactClass::SexActMechanicsAnalOrgasm
                | ArtefactClass::SexActMechanicsSuccessiveOrgasmChains
        )
    }

    #[must_use]
    pub fn name(&self) -> String {
        match self {
            ArtefactClass::Code => "code".to_owned(),
            ArtefactClass::Data => "data".to_owned(),
            ArtefactClass::Assets => "assets".to_owned(),
            ArtefactClass::RuntimeSemantics => "runtime_semantics".to_owned(),
            ArtefactClass::SexActAnimations => "sex_act_animations".to_owned(),
            ArtefactClass::SexActSound => "sex_act_sound".to_owned(),
            ArtefactClass::SexActMechanics => "sex_act_mechanics".to_owned(),
            ArtefactClass::SexDialogue => "sex_dialogue".to_owned(),
            ArtefactClass::WorldCreation => "world_creation".to_owned(),
            ArtefactClass::CharacterCreation => "character_creation".to_owned(),
            ArtefactClass::JigglePhysics => "jiggle_physics".to_owned(),
            ArtefactClass::ExpressionSystems => "expression_systems".to_owned(),
            ArtefactClass::SexToyUse => "sex_toy_use".to_owned(),
            ArtefactClass::HypnosisMechanics => "hypnosis_mechanics".to_owned(),
            ArtefactClass::HypnosisEffects => "hypnosis_effects".to_owned(),
            ArtefactClass::HypnosisDialogue => "hypnosis_dialogue".to_owned(),
            ArtefactClass::SexActMechanicsVaginalOrgasm => {
                "sex_act_mechanics.orgasm.vaginal".to_owned()
            }
            ArtefactClass::SexActMechanicsClitoralOrgasm => {
                "sex_act_mechanics.orgasm.clitoral".to_owned()
            }
            ArtefactClass::SexActMechanicsBreastOrgasm => {
                "sex_act_mechanics.orgasm.breast_milking".to_owned()
            }
            ArtefactClass::SexActMechanicsAnalOrgasm => "sex_act_mechanics.orgasm.anal".to_owned(),
            ArtefactClass::SexActMechanicsSuccessiveOrgasmChains => {
                "sex_act_mechanics.successive_orgasm_state_chains".to_owned()
            }
            ArtefactClass::Custom(s) => s.clone(),
        }
    }
}

/// Where a reconciled class was handed off at adaptation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandoffTarget {
    /// Deterministic rig/curve data into an engine's animation tooling.
    EngineAnimation { engine: String },
    /// An audio tooling / MCP surface that owns the material.
    AudioSurface { surface: String },
    /// A documented, clean-room-implementable specification home.
    MechanicsSpecification { home: String },
    /// A dialogue tooling / MCP surface that owns scene text.
    DialogueSurface { surface: String },
    /// The world-building home for setting construction data/rules.
    WorldBuilding { home: String },
    /// The character-system home for definitions and creation systems.
    CharacterSystem { home: String },
    /// A physics tooling surface taking parameter sets + behaviour specs.
    PhysicsTooling { surface: String },
    /// An expression tooling surface taking rigs/frames + state logic.
    ExpressionTooling { surface: String },
    /// A documented toy-interaction specification home.
    ToyInteractionSpecification { home: String },
    /// An effects tooling surface taking trance/post-hypnotic
    /// presentations and trigger/response bindings.
    EffectsTooling { surface: String },
    /// A named fleet home (generic classes).
    FleetHome { home: String },
    /// A registered skill produced from the class.
    Skill { skill_id: String },
    /// An MCP update proposal filed to the owning programme, with
    /// evidence. Bareback never silently rewrites another programme's
    /// tools; a proposal is the hand-off.
    McpUpdateProposal { programme: String },
}

impl HandoffTarget {
    /// Whether this target is an admissible hand-off for the class.
    /// A taxonomy-derived `Custom` subclass is judged by its parent
    /// class's admissible kinds (kind inheritance — loop iteration
    /// 2, Pax ruling 2026-12-20): presence of a hand-off is not
    /// enough when the kind belongs to a different discipline.
    #[must_use]
    pub fn fits(&self, class: &ArtefactClass) -> bool {
        let parent;
        let class = match class {
            ArtefactClass::Custom(_) => match class.taxonomy_parent() {
                Some(resolved) => {
                    parent = resolved;
                    &parent
                }
                None => class,
            },
            _ => class,
        };
        let via_skill_or_proposal = matches!(
            self,
            HandoffTarget::Skill { .. } | HandoffTarget::McpUpdateProposal { .. }
        );
        match class {
            ArtefactClass::SexActAnimations => {
                via_skill_or_proposal || matches!(self, HandoffTarget::EngineAnimation { .. })
            }
            ArtefactClass::SexActSound => {
                via_skill_or_proposal || matches!(self, HandoffTarget::AudioSurface { .. })
            }
            ArtefactClass::SexDialogue => {
                via_skill_or_proposal || matches!(self, HandoffTarget::DialogueSurface { .. })
            }
            ArtefactClass::WorldCreation => {
                via_skill_or_proposal || matches!(self, HandoffTarget::WorldBuilding { .. })
            }
            ArtefactClass::CharacterCreation => {
                via_skill_or_proposal || matches!(self, HandoffTarget::CharacterSystem { .. })
            }
            ArtefactClass::JigglePhysics => {
                via_skill_or_proposal || matches!(self, HandoffTarget::PhysicsTooling { .. })
            }
            ArtefactClass::ExpressionSystems => {
                via_skill_or_proposal || matches!(self, HandoffTarget::ExpressionTooling { .. })
            }
            ArtefactClass::SexToyUse => {
                via_skill_or_proposal
                    || matches!(self, HandoffTarget::ToyInteractionSpecification { .. })
            }
            ArtefactClass::HypnosisMechanics => {
                via_skill_or_proposal
                    || matches!(self, HandoffTarget::MechanicsSpecification { .. })
            }
            ArtefactClass::HypnosisEffects => {
                via_skill_or_proposal || matches!(self, HandoffTarget::EffectsTooling { .. })
            }
            ArtefactClass::HypnosisDialogue => {
                via_skill_or_proposal || matches!(self, HandoffTarget::DialogueSurface { .. })
            }
            c if c.is_mechanics_subclass() || *c == ArtefactClass::SexActMechanics => {
                via_skill_or_proposal
                    || matches!(self, HandoffTarget::MechanicsSpecification { .. })
            }
            _ => true,
        }
    }
}

/// Lifecycle state of one artefact class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassState {
    Unseen,
    Extracted,
    Verified,
    Adapted,
    Built,
    Excluded,
}

impl ClassState {
    #[must_use]
    pub fn is_reconciled(&self) -> bool {
        matches!(
            self,
            ClassState::Adapted | ClassState::Built | ClassState::Excluded
        )
    }

    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            ClassState::Unseen => "unseen",
            ClassState::Extracted => "extracted",
            ClassState::Verified => "verified",
            ClassState::Adapted => "adapted",
            ClassState::Built => "built",
            ClassState::Excluded => "excluded",
        }
    }
}

/// One census line: state, the stage whose exit requires it, evidence
/// digests, and (once reconciled) where it went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassRecord {
    pub state: ClassState,
    /// The stage that owns this class's reconciliation for exit gating.
    pub scope_stage: Stage,
    #[serde(default)]
    pub evidence_digests: Vec<String>,
    #[serde(default)]
    pub handoff: Option<HandoffTarget>,
    /// Required when `state == Excluded`.
    #[serde(default)]
    pub owner_ruling_id: Option<String>,
}

impl ClassRecord {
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

/// The census algebra: a set of named classes with per-class states.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Census {
    pub classes: BTreeMap<ArtefactClass, ClassRecord>,
}

impl Census {
    /// A census carrying every mandatory class (including the three
    /// NSFW content classes) as `Unseen`, scoped to the stages that
    /// reconcile them.
    #[must_use]
    pub fn standard() -> Self {
        let mut classes = BTreeMap::new();
        let scope = [
            (ArtefactClass::Code, Stage::S3Adaptation),
            (ArtefactClass::Data, Stage::S3Adaptation),
            (ArtefactClass::Assets, Stage::S3Adaptation),
            (ArtefactClass::RuntimeSemantics, Stage::S3Adaptation),
            (ArtefactClass::SexActAnimations, Stage::S3Adaptation),
            (ArtefactClass::SexActSound, Stage::S3Adaptation),
            (ArtefactClass::SexActMechanics, Stage::S3Adaptation),
            (ArtefactClass::SexDialogue, Stage::S3Adaptation),
            (ArtefactClass::WorldCreation, Stage::S3Adaptation),
            (ArtefactClass::CharacterCreation, Stage::S3Adaptation),
            (ArtefactClass::JigglePhysics, Stage::S3Adaptation),
            (ArtefactClass::ExpressionSystems, Stage::S3Adaptation),
            (ArtefactClass::SexToyUse, Stage::S3Adaptation),
            (
                ArtefactClass::SexActMechanicsVaginalOrgasm,
                Stage::S3Adaptation,
            ),
            (
                ArtefactClass::SexActMechanicsClitoralOrgasm,
                Stage::S3Adaptation,
            ),
            (
                ArtefactClass::SexActMechanicsBreastOrgasm,
                Stage::S3Adaptation,
            ),
            (
                ArtefactClass::SexActMechanicsAnalOrgasm,
                Stage::S3Adaptation,
            ),
            (
                ArtefactClass::SexActMechanicsSuccessiveOrgasmChains,
                Stage::S3Adaptation,
            ),
            (ArtefactClass::HypnosisMechanics, Stage::S3Adaptation),
            (ArtefactClass::HypnosisEffects, Stage::S3Adaptation),
            (ArtefactClass::HypnosisDialogue, Stage::S3Adaptation),
        ];
        for (class, stage) in scope {
            classes.insert(class, ClassRecord::unseen(stage));
        }
        Self { classes }
    }

    pub fn set(&mut self, class: ArtefactClass, record: ClassRecord) {
        self.classes.insert(class, record);
    }

    #[must_use]
    pub fn get(&self, class: &ArtefactClass) -> Option<&ClassRecord> {
        self.classes.get(class)
    }

    /// Names of classes in `stage`'s scope that are not reconciled.
    #[must_use]
    pub fn unreconciled_in_stage(&self, stage: Stage) -> Vec<ArtefactClass> {
        self.classes
            .iter()
            .filter(|(_, r)| r.scope_stage == stage && !r.is_reconciled())
            .map(|(c, _)| c.clone())
            .collect()
    }

    /// All unreconciled classes, by name, in deterministic order.
    #[must_use]
    pub fn unreconciled(&self) -> Vec<ArtefactClass> {
        self.classes
            .iter()
            .filter(|(_, r)| !r.is_reconciled())
            .map(|(c, _)| c.clone())
            .collect()
    }

    /// Mandatory classes missing from the census entirely.
    #[must_use]
    pub fn missing_mandatory(&self) -> Vec<ArtefactClass> {
        ArtefactClass::MANDATORY
            .iter()
            .filter(|c| !self.classes.contains_key(*c))
            .cloned()
            .collect()
    }

    /// Structural defects that block reconciliation regardless of
    /// state: a reconciled sex-content class without an admissible
    /// hand-off, or an exclusion without an Owner ruling id.
    #[must_use]
    pub fn structural_defects(&self) -> Vec<GateRefusal> {
        let mut out = Vec::new();
        for (class, record) in &self.classes {
            if record.state == ClassState::Excluded && record.owner_ruling_id.is_none() {
                out.push(GateRefusal::ExclusionWithoutRuling {
                    class: class.clone(),
                });
            }
            if record.is_reconciled() && class.is_sex_content_class() {
                match &record.handoff {
                    None => out.push(GateRefusal::SexClassMissingHandoff {
                        class: class.clone(),
                    }),
                    Some(h) if !h.fits(class) => out.push(GateRefusal::SexClassWrongHandoff {
                        class: class.clone(),
                    }),
                    Some(_) => {}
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
            let names: Vec<String> = open.iter().map(ArtefactClass::name).collect();
            format!(
                "Residual: {} unreconciled class(es): {}.",
                open.len(),
                names.join(", ")
            )
        }
    }
}

/// How the play gate evidence was produced. Only a native-Linux play
/// of the real build counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayRunner {
    NativeLinux,
    Wine,
    Proton,
    HarnessReplay,
}

/// Evidence attached at S5.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayEvidence {
    pub session_record_digest: String,
    pub clip_digests: Vec<String>,
    pub runner: PlayRunner,
}

/// A structured reason a gate refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GateRefusal {
    NotCleared {
        clearance: Clearance,
    },
    MissingMandatoryClass {
        class: ArtefactClass,
    },
    UnreconciledClass {
        class: ArtefactClass,
        state: ClassState,
    },
    SexClassMissingHandoff {
        class: ArtefactClass,
    },
    SexClassWrongHandoff {
        class: ArtefactClass,
    },
    ExclusionWithoutRuling {
        class: ArtefactClass,
    },
    MissingPlayEvidence,
    PlayEvidenceNotNative,
    InputHashDrift,
    WrongStage {
        expected: Stage,
        actual: Stage,
    },
}

impl fmt::Display for GateRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GateRefusal::NotCleared { clearance } => {
                write!(f, "title is not CLEARED of record ({clearance:?})")
            }
            GateRefusal::MissingMandatoryClass { class } => {
                write!(
                    f,
                    "mandatory class {} is missing from the census",
                    class.name()
                )
            }
            GateRefusal::UnreconciledClass { class, state } => write!(
                f,
                "class {} is unreconciled (state: {})",
                class.name(),
                state.label()
            ),
            GateRefusal::SexClassMissingHandoff { class } => write!(
                f,
                "named NSFW-taxonomy class {} is reconciled without a named hand-off",
                class.name()
            ),
            GateRefusal::SexClassWrongHandoff { class } => write!(
                f,
                "named NSFW-taxonomy class {} carries an inadmissible hand-off target",
                class.name()
            ),
            GateRefusal::ExclusionWithoutRuling { class } => {
                write!(
                    f,
                    "class {} is excluded without an Owner ruling id",
                    class.name()
                )
            }
            GateRefusal::MissingPlayEvidence => f.write_str("no play-gate evidence attached"),
            GateRefusal::PlayEvidenceNotNative => f.write_str(
                "play evidence was not produced by a native-Linux play of the real build",
            ),
            GateRefusal::InputHashDrift => {
                f.write_str("the original's input hashes drifted mid-run")
            }
            GateRefusal::WrongStage { expected, actual } => {
                write!(f, "stage mismatch: expected {expected}, run is at {actual}")
            }
        }
    }
}

/// The gate's verdict. Pure and total: every input yields a decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GateDecision {
    Allow,
    Refuse { reasons: Vec<GateRefusal> },
}

impl GateDecision {
    #[must_use]
    pub fn is_allow(&self) -> bool {
        matches!(self, GateDecision::Allow)
    }
}

/// Run lifecycle state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Queued,
    Running,
    Blocked { blocker_id: String },
    GateFailed { stage: Stage },
    Closed,
    Aborted,
}

/// One title's run through the spine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub id: String,
    pub title: String,
    pub clearance: Clearance,
    pub state: RunState,
    pub stage: Stage,
    pub census: Census,
    #[serde(default)]
    pub play_evidence: Option<PlayEvidence>,
    /// SHA-256 manifest digest of the original, taken at S0.
    pub input_manifest_digest: String,
    /// Re-observed digest; set when a mid-run check re-reads the input.
    #[serde(default)]
    pub observed_input_digest: Option<String>,
}

impl Run {
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        clearance: Clearance,
        input_manifest_digest: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            clearance,
            state: RunState::Queued,
            stage: Stage::S0IntakeCensus,
            census: Census::standard(),
            play_evidence: None,
            input_manifest_digest: input_manifest_digest.into(),
            observed_input_digest: None,
        }
    }

    #[must_use]
    pub fn can_enqueue(&self) -> bool {
        !matches!(self.clearance, Clearance::Excluded | Clearance::NeverTouch)
    }

    /// Advance one stage. The only stage-transition path; it consults
    /// [`decide_stage_exit`] and mutates only on `Allow`.
    pub fn advance(&mut self) -> GateDecision {
        let decision = decide_stage_exit(self, self.stage);
        if decision.is_allow() {
            if let Some(next) = self.stage.next() {
                self.stage = next;
                self.state = RunState::Running;
            }
        } else if let GateDecision::Refuse { .. } = decision {
            self.state = RunState::GateFailed { stage: self.stage };
        }
        decision
    }

    /// Close the run. The only closure path; consults
    /// [`decide_closure`] and mutates only on `Allow`.
    pub fn close(&mut self) -> GateDecision {
        let decision = decide_closure(self);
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

    /// The report generator. There is no code path in this crate that
    /// claims completion without the mechanical residual line: the
    /// word "complete" appears only inside this function, always
    /// adjacent to [`Census::residual_line`].
    #[must_use]
    pub fn report(&self) -> String {
        let residual = self.census.residual_line();
        if self.state == RunState::Closed {
            format!(
                "Run {} ({}) is complete at closure. {}",
                self.id, self.title, residual
            )
        } else {
            format!(
                "Run {} ({}) is not complete: state {:?}, stage {}. {}",
                self.id, self.title, self.state, self.stage, residual
            )
        }
    }
}

/// The pure stage-exit gate: `decide(census_state, stage)` in the
/// design's phlowgard shape — total, fail-closed, no ambient inputs.
#[must_use]
pub fn decide_stage_exit(run: &Run, stage: Stage) -> GateDecision {
    let mut reasons = Vec::new();
    if stage != run.stage {
        reasons.push(GateRefusal::WrongStage {
            expected: stage,
            actual: run.stage,
        });
    }
    if stage == Stage::S0IntakeCensus && run.clearance != Clearance::Cleared {
        reasons.push(GateRefusal::NotCleared {
            clearance: run.clearance,
        });
    }
    for class in run.census.missing_mandatory() {
        reasons.push(GateRefusal::MissingMandatoryClass { class });
    }
    reasons.extend(run.census.structural_defects());
    if let Some(observed) = &run.observed_input_digest
        && *observed != run.input_manifest_digest
    {
        reasons.push(GateRefusal::InputHashDrift);
    }
    for class in run
        .census
        .unreconciled_in_stage(stage_scope_for_exit(stage))
    {
        if let Some(record) = run.census.get(&class) {
            reasons.push(GateRefusal::UnreconciledClass {
                class,
                state: record.state.clone(),
            });
        }
    }
    if stage == Stage::S5PlayGate {
        match &run.play_evidence {
            None => reasons.push(GateRefusal::MissingPlayEvidence),
            Some(ev) if ev.runner != PlayRunner::NativeLinux || ev.clip_digests.is_empty() => {
                reasons.push(GateRefusal::PlayEvidenceNotNative)
            }
            Some(_) => {}
        }
    }
    if reasons.is_empty() {
        GateDecision::Allow
    } else {
        GateDecision::Refuse { reasons }
    }
}

/// Which stage's scope must be reconciled to exit `stage`. Census
/// reconciliation is owned by S3 (adaptation); the other stages gate
/// on their own completion evidence, so their census scope is empty
/// except where the census model assigns classes to them.
fn stage_scope_for_exit(stage: Stage) -> Stage {
    stage
}

/// The pure closure gate: every class reconciled, every structural
/// rule satisfied, native play evidence attached.
#[must_use]
pub fn decide_closure(run: &Run) -> GateDecision {
    let mut reasons = Vec::new();
    if run.stage != Stage::S6ClosureCensus {
        reasons.push(GateRefusal::WrongStage {
            expected: Stage::S6ClosureCensus,
            actual: run.stage,
        });
    }
    if run.clearance != Clearance::Cleared {
        reasons.push(GateRefusal::NotCleared {
            clearance: run.clearance,
        });
    }
    for class in run.census.missing_mandatory() {
        reasons.push(GateRefusal::MissingMandatoryClass { class });
    }
    reasons.extend(run.census.structural_defects());
    for class in run.census.unreconciled() {
        if let Some(record) = run.census.get(&class) {
            reasons.push(GateRefusal::UnreconciledClass {
                class,
                state: record.state.clone(),
            });
        }
    }
    match &run.play_evidence {
        None => reasons.push(GateRefusal::MissingPlayEvidence),
        Some(ev) if ev.runner != PlayRunner::NativeLinux || ev.clip_digests.is_empty() => {
            reasons.push(GateRefusal::PlayEvidenceNotNative)
        }
        Some(_) => {}
    }
    if let Some(observed) = &run.observed_input_digest
        && *observed != run.input_manifest_digest
    {
        reasons.push(GateRefusal::InputHashDrift);
    }
    if reasons.is_empty() {
        GateDecision::Allow
    } else {
        GateDecision::Refuse { reasons }
    }
}
