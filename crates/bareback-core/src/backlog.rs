//! The improvement loop's seeded first backlog, from the capability
//! evaluation's gap register (hatch
//! `~/workspace/re-capability-eval-20261220/GAP-REGISTER.md`).
//!
//! S-1 and S-4 are active blockers owned here. S-2 and S-3 are
//! Maji_Iki critical-path items already owned by live lanes; they are
//! carried as references, never duplicated as work items.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockerClass {
    MissingTool,
    ToolDefect,
    SkillGap,
    SkillDefect,
    Env,
    Broker,
    Premise,
    LandingQueue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BacklogDisposition {
    /// Bareback's loop owns the cure.
    Active,
    /// Another lane owns the cure; this record only points at it.
    Reference,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockerRecord {
    pub id: String,
    pub register_ref: String,
    pub class: BlockerClass,
    pub disposition: BacklogDisposition,
    /// Normalised (rung, class, signature) recurrence key.
    pub recurrence_key: String,
    pub summary: String,
    pub recurrence_count: u32,
    #[serde(default)]
    pub addressed_by: Option<String>,
}

impl BlockerRecord {
    fn new(
        id: &str,
        register_ref: &str,
        class: BlockerClass,
        disposition: BacklogDisposition,
        recurrence_key: &str,
        summary: &str,
    ) -> Self {
        Self {
            id: id.to_owned(),
            register_ref: register_ref.to_owned(),
            class,
            disposition,
            recurrence_key: recurrence_key.to_owned(),
            summary: summary.to_owned(),
            recurrence_count: 1,
            addressed_by: None,
        }
    }
}

/// The seeded backlog, in register order.
#[must_use]
pub fn seeded_backlog() -> Vec<BlockerRecord> {
    vec![
        BlockerRecord::new(
            "BB-S1",
            "GAP-REGISTER S-1",
            BlockerClass::LandingQueue,
            BacklogDisposition::Active,
            "availability|landing-queue|deployed-card-absent",
            "~20 gated fathom rungs exist only on unpushed branches and are absent from the deployed server's card; rung plans must pass the deployed-card availability gate, and the landings need a queue with an owner.",
        ),
        BlockerRecord::new(
            "BB-S4",
            "GAP-REGISTER S-4",
            BlockerClass::ToolDefect,
            BacklogDisposition::Active,
            "census_rpyc|tool-defect|py2-constructs-refused",
            "The rpyc decompiler refuses Py2-era constructs (PyExpr NEWOBJ-with-args, EndTranslate, TranslateString outside the proven set); a staged Ren'Py title refused 47/47 files by name.",
        ),
        BlockerRecord::new(
            "BB-S2-REF",
            "GAP-REGISTER S-2 (G-35)",
            BlockerClass::MissingTool,
            BacklogDisposition::Reference,
            "sprite-bindings|missing-tool|part-atlas-unresolved",
            "Reference only: Maji_Iki part-to-atlas binding extraction is owned by the Maji lanes (branch pax/fathom-sprite-bindings-20261220). Not duplicated here.",
        ),
        BlockerRecord::new(
            "BB-S3-REF",
            "GAP-REGISTER S-3 (G-35b)",
            BlockerClass::ToolDefect,
            BacklogDisposition::Reference,
            "part_rig|tool-defect|runtime-semantics-0.551",
            "Reference only: Maji_Iki 0.551 runtime semantics in part_rig are owned by the 0.551 adaptation lane commissioned 2026-12-20. Not duplicated here.",
        ),
    ]
}

/// Count of seeded records that are active work for the loop
/// (references excluded).
#[must_use]
pub fn seeded_active_count() -> usize {
    seeded_backlog()
        .iter()
        .filter(|b| b.disposition == BacklogDisposition::Active)
        .count()
}
