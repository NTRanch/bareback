//! The improvement loop's seeded first backlog, from the capability
//! evaluation's gap register (hatch
//! `~/workspace/re-capability-eval-20261220/GAP-REGISTER.md`).
//!
//! S-1 and S-4 are active blockers owned here. S-6 and S-7 were
//! seeded by the harness's own verification grill (2026-12-21,
//! loop iteration 3): the trait-only production surfaces and the
//! event store's missing record variants. S-2 and S-3 are
//! Maji_Iki critical-path items owned by the Maji lanes; they are
//! carried as references, never duplicated as work items. S-3's
//! underlying blocker was addressed by the 0.551 adaptation landing
//! (torogao `d2038c3`, 2026-12-20); the record is kept so the
//! recurrence key stays addressable. S-5 is a premise defect found
//! by the loop's own grill (2026-12-20): a stale registry copy on
//! the serving side — cured by a hash-verified registry sync in
//! loop iteration 2 (2026-12-20).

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

    fn addressed(mut self, by: &str) -> Self {
        self.addressed_by = Some(by.to_owned());
        self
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
            "20 gated fathom rungs exist only on unpushed branches and are absent from the deployed server's card (probed by name against fathom 0.9.12, gap register re-derived 2026-12-20: census_cpk, census_efkefc, census_playmaker_fsm, census_ruby_marshal, census_rpgmaker_data, decrypt_pgmmv_enc, write_unreal_pak, census_swf, census_sevenz_archive, census_wolf_project, census_gamemaker_yyc, census_maya_ascii, census_blend_model, census_framework_db, census_hxcpp_binary, census_mp4_header, census_animator_graph_packed, produce_il2cpp_index, census_inmin_archive, extract_inmin_archive); rung plans must pass the deployed-card availability gate, and the landings need a queue with an owner. Currency (loop iteration 2, 2026-12-20): a P1 consolidation branch (local p1-merge-main, unlanded) now carries adjacent landings — the decrypt_pgmmv_resources verb, extract_rpgmaker_mz_data, the fathom-crypto crate, the Yusha tools fold — none of which is one of the 20 named rungs; the pgmmv_enc module merge was reverted on that branch, so decrypt_pgmmv_enc remains unresolved even there. Fathom main has since gained the four shader rungs (da84dcf, 328 tools) while the deployed card remains 0.9.12 / 324, so the count against the deployed card stands at 20.",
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
            "Reference only: the title-level need was met by the Maji lanes (S1 frozen sprite-part docs staged and gated; Maji closure census section 1.6 discharged 2026-12-20, 5,544/5,544 sprite payloads held). The general fathom rung remains branch-only (pax/fathom-sprite-bindings-20261220, unlanded) and folds under BB-S1's landing queue. Not duplicated here.",
        ),
        BlockerRecord::new(
            "BB-S3-REF",
            "GAP-REGISTER S-3 (G-35b)",
            BlockerClass::ToolDefect,
            BacklogDisposition::Reference,
            "part_rig|tool-defect|runtime-semantics-0.551",
            "Reference only: Maji_Iki 0.551 runtime semantics in part_rig, addressed by the 0.551 adaptation landing (torogao d2038c3, 2026-12-20; 154/173 comprehension entries adapted, incl. the part_rig semantics corrections). Kept so the recurrence key stays addressable; not duplicated here.",
        )
        .addressed(
            "torogao d2038c3 (0.551 adaptation landing, 2026-12-20)",
        ),
        BlockerRecord::new(
            "BB-S5",
            "loop grill 2026-12-20 (iteration 1)",
            BlockerClass::Premise,
            BacklogDisposition::Reference,
            "skills|premise|primo-registry-copy-stale",
            "Reference only, addressed: the primo copy of the skill-trust registry (primo ~/.local/share/skills/fleet-skill-trust-record/registry.json) held 663 skills (next_id SK-664, updated 2026-12-20T21:13:33Z), 20 behind the hatch registry of record. Cured in loop iteration 2 (2026-12-20, Pax ruling 5) by a verified-transfer sync of the registry file: both copies now read 685 skills (next_id SK-687, updated 2026-12-21T06:27:04Z), sha256 8c19fdac5048bc220a2a852d3562985477d3f0e2b36f1fc0a9b26951ece26bd1 identical on both sides. The 683-to-685 growth since iteration 1 reconciles as +SK-0685/+SK-0686 (the shader programme's two skills). Kept so the recurrence key stays addressable; fresh drift between the copies reopens it.",
        )
        .addressed(
            "loop iteration 2 registry sync (2026-12-20): verified-transfer, sha256 8c19fdac on both copies, 685 skills / next_id SK-687",
        ),
        BlockerRecord::new(
            "BB-S6",
            "verification grill 2026-12-21 (iteration 3)",
            BlockerClass::MissingTool,
            BacklogDisposition::Active,
            "clients|missing-tool|trait-only-production-surfaces",
            "The skills and broker surfaces are disciplined trait shapes with test-proven semantics but no production clients: bareback-skills' SkillSource has no gunsmith SEP-2640 implementation and no concrete hatch-authoring-set source, and bareback-sched's BrokerClient has no client for the primo heavy broker (nothing in the tree references primo-heavy-broker.sh). Until a production client lands behind each trait, skill fetching and broker submission cannot run outside tests. Grill of record: hatch ~/workspace/bareback-verification-20261221/RECORD.md (claims 4-5).",
        ),
        BlockerRecord::new(
            "BB-S7",
            "verification grill 2026-12-21 (iteration 3)",
            BlockerClass::ToolDefect,
            BacklogDisposition::Active,
            "store|tool-defect|resolution-and-call-records-unpersisted",
            "The event store has no RunEvent variant carrying skill-pin resolutions or MCP call records, so DESIGN \u{00a7}7's every-call-logged-into-the-run and \u{00a7}5's fallback-recorded-in-the-run hold only in memory: ResolvedSkill.fallback_reason and the McpClient digest log are return values, never persisted run record. First observed in loop iteration 1, re-verified open by the 2026-12-21 grill at c9ec7e7. Cure: add the event variants, wire emission at resolution and call time, and prove replay reproduces them.",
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
