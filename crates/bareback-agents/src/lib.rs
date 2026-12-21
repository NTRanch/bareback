//! Bareback agent adapters behind the `AgentPort` trait.
//!
//! Bindings from the capability evaluation (MODEL-EVAL.md), as types:
//! - Local-model labour is confined to SK-0642-style *comprehension
//!   proposals* behind an execution gate. Its self-reported confidence
//!   label is discarded — the lane rubric computes the recorded
//!   confidence. It has no error recovery (the driver owns retries),
//!   no write path to the census, and it never makes keeper or
//!   exclusion calls: those task kinds are refused by the adapter.
//! - `num_ctx` is bound to 8192 in the local adapter's types, not by
//!   convention (an unbound probe OOM-killed the box at registration).
//! - The Anthropic adapter is the pinned stub in `bareback-anthropic`:
//!   no API spend without a per-run Owner authorisation.

use bareback_core::ArtefactClass;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// What kind of labour a task asks for. The kind decides which
/// adapters may serve it — this is where "the model never makes
/// keeper/exclusion calls" is enforced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskKind {
    /// SK-0642-style comprehension proposal over a decompiled body.
    ComprehensionProposal,
    /// Census drafting against a tool ground truth.
    CensusDraft,
    /// Judgement work: mechanism scans, premise verification.
    LaneJudgement,
    /// Keeper-critical exclusion. Lane/Owner only, by construction.
    KeeperExclusion,
    /// A census line or verification verdict. Never model labour.
    CensusVerdict,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentTask {
    pub id: String,
    pub kind: TaskKind,
    pub prompt: String,
    #[serde(default)]
    pub artefact_class: Option<ArtefactClass>,
}

/// A raw proposal from an adapter. `confidence_label` is whatever the
/// proposer claimed; it is *never* read as signal (evaluation:
/// calibration 0/2, inflation persistent across 81 prior labels).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawProposal {
    pub content: String,
    pub confidence_label: Option<String>,
    pub evidence_refs: Vec<String>,
}

/// A proposal that passed its execution gate. The recorded confidence
/// is computed by the lane rubric, not carried from the proposer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptedProposal {
    pub content: String,
    pub evidence_refs: Vec<String>,
    pub rubric_confidence: RubricConfidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RubricConfidence {
    Low,
    Medium,
    High,
}

/// The lane rubric: confidence from verifiable properties of the
/// proposal (evidence count and whether the gate could check it), not
/// from the proposer's self-report.
#[must_use]
pub fn rubric_confidence(proposal: &RawProposal, gate_checked: bool) -> RubricConfidence {
    if !gate_checked {
        return RubricConfidence::Low;
    }
    match proposal.evidence_refs.len() {
        0 => RubricConfidence::Low,
        1 => RubricConfidence::Medium,
        _ => RubricConfidence::High,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentError {
    /// This adapter may not serve this task kind, by construction.
    KindRefused {
        adapter: String,
        kind: TaskKind,
    },
    /// The execution gate rejected the proposal.
    GateRejected {
        detail: String,
    },
    /// The adapter is a stub / not authorised for this run.
    Unavailable {
        detail: String,
    },
    Io {
        detail: String,
    },
}

impl std::fmt::Display for AgentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AgentError::KindRefused { adapter, kind } => {
                write!(f, "{adapter} refuses task kind {kind:?} by construction")
            }
            AgentError::GateRejected { detail } => write!(f, "execution gate rejected: {detail}"),
            AgentError::Unavailable { detail } => write!(f, "adapter unavailable: {detail}"),
            AgentError::Io { detail } => write!(f, "adapter I/O: {detail}"),
        }
    }
}

impl std::error::Error for AgentError {}

/// The port every labour adapter implements.
pub trait AgentPort {
    fn adapter_id(&self) -> &str;
    fn propose(&mut self, task: &AgentTask) -> Result<RawProposal, AgentError>;
}

/// An execution gate: the only way a proposal enters the record.
pub trait ExecutionGate {
    fn verify(&mut self, task: &AgentTask, proposal: &RawProposal) -> Result<(), String>;
}

/// An adapter wrapped in its execution gate. `submit` is the record's
/// front door: gate first, rubric confidence second, proposer's label
/// nowhere.
pub struct GatedAgent<P: AgentPort, G: ExecutionGate> {
    port: P,
    gate: G,
}

impl<P: AgentPort, G: ExecutionGate> GatedAgent<P, G> {
    pub fn new(port: P, gate: G) -> Self {
        Self { port, gate }
    }

    pub fn submit(&mut self, task: &AgentTask) -> Result<AcceptedProposal, AgentError> {
        let raw = self.port.propose(task)?;
        self.gate
            .verify(task, &raw)
            .map_err(|detail| AgentError::GateRejected { detail })?;
        Ok(AcceptedProposal {
            content: raw.content.clone(),
            evidence_refs: raw.evidence_refs.clone(),
            rubric_confidence: rubric_confidence(&raw, true),
        })
    }
}

/// `num_ctx`, bound in the type: the only value this type can hold
/// for the local adapter is the registered bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumCtx(u32);

impl NumCtx {
    pub const BOUND: u32 = 8192;

    /// The bound itself.
    #[must_use]
    pub fn bound() -> Self {
        Self(Self::BOUND)
    }

    /// Any other value is refused at construction — there is no
    /// "unbound" state to drift into.
    pub fn try_new(value: u32) -> Result<Self, AgentError> {
        if value == Self::BOUND {
            Ok(Self(value))
        } else {
            Err(AgentError::Unavailable {
                detail: format!("num_ctx {value} refused: the bound is {}", Self::BOUND),
            })
        }
    }

    #[must_use]
    pub fn value(self) -> u32 {
        self.0
    }
}

/// The local model endpoint (Coder-14B via rose in production; a fake
/// in tests). The adapter passes its bound `num_ctx` on every call.
pub trait ModelClient {
    fn complete(&mut self, prompt: &str, num_ctx: NumCtx) -> Result<String, AgentError>;
}

/// The local adapter: comprehension proposals and census drafts only,
/// behind the caller's execution gate (see [`GatedAgent`]).
pub struct LocalAdapter<C: ModelClient> {
    client: C,
    num_ctx: NumCtx,
}

impl<C: ModelClient> LocalAdapter<C> {
    #[must_use]
    pub fn new(client: C) -> Self {
        Self {
            client,
            num_ctx: NumCtx::bound(),
        }
    }
}

impl<C: ModelClient> AgentPort for LocalAdapter<C> {
    fn adapter_id(&self) -> &str {
        "local-coder-14b"
    }

    fn propose(&mut self, task: &AgentTask) -> Result<RawProposal, AgentError> {
        match task.kind {
            TaskKind::ComprehensionProposal | TaskKind::CensusDraft => {}
            kind => {
                return Err(AgentError::KindRefused {
                    adapter: self.adapter_id().to_owned(),
                    kind,
                });
            }
        }
        let content = self.client.complete(&task.prompt, self.num_ctx)?;
        Ok(RawProposal {
            content,
            // The model's label, carried only so the record can show
            // it was discarded; the rubric never reads it.
            confidence_label: Some("high".to_owned()),
            evidence_refs: Vec::new(),
        })
    }
}

/// The lane adapter: emits a brief file from the lane-brief template
/// shape and ingests the lane's handoff file. Lane labour is async by
/// nature; the brief *is* the dispatch.
pub struct LaneAdapter {
    pub brief_dir: PathBuf,
    pub handoff_dir: PathBuf,
}

impl LaneAdapter {
    /// Write the brief for `task` and return its path.
    pub fn emit_brief(&self, task: &AgentTask) -> Result<PathBuf, AgentError> {
        std::fs::create_dir_all(&self.brief_dir).map_err(|e| AgentError::Io {
            detail: e.to_string(),
        })?;
        let path = self.brief_dir.join(format!("{}.md", task.id));
        let body = format!(
            "# Lane brief: {}\n\nKind: {:?}\nArtefact class: {}\n\n{}\n",
            task.id,
            task.kind,
            task.artefact_class
                .as_ref()
                .map_or_else(|| "-".to_owned(), ArtefactClass::name),
            task.prompt
        );
        std::fs::write(&path, body).map_err(|e| AgentError::Io {
            detail: e.to_string(),
        })?;
        Ok(path)
    }

    /// Read a lane's handoff for `task_id`, when it has landed.
    pub fn ingest_handoff(&self, task_id: &str) -> Result<Option<String>, AgentError> {
        let path = self.handoff_dir.join(format!("{task_id}.md"));
        if !path.exists() {
            return Ok(None);
        }
        std::fs::read_to_string(&path)
            .map(Some)
            .map_err(|e| AgentError::Io {
                detail: e.to_string(),
            })
    }
}

impl AgentPort for LaneAdapter {
    fn adapter_id(&self) -> &str {
        "lane"
    }

    fn propose(&mut self, task: &AgentTask) -> Result<RawProposal, AgentError> {
        let path = self.emit_brief(task)?;
        Ok(RawProposal {
            content: format!("brief emitted at {}", path.display()),
            confidence_label: None,
            evidence_refs: vec![path.display().to_string()],
        })
    }
}

/// The Anthropic adapter: the pinned stub. It dispatches nothing and
/// spends nothing unless a future act wires it under a per-run Owner
/// authorisation.
pub struct AnthropicStubAdapter {
    pub authorisation: bareback_anthropic::ApiAuthorisation,
}

impl AgentPort for AnthropicStubAdapter {
    fn adapter_id(&self) -> &str {
        "anthropic"
    }

    fn propose(&mut self, _task: &AgentTask) -> Result<RawProposal, AgentError> {
        if !self.authorisation.authorised {
            return Err(AgentError::Unavailable {
                detail: format!(
                    "API labour not authorised for this run (SDK pinned at {}); the harness runs at $0 spend on lane + local labour",
                    bareback_anthropic::PINNED_SDK_VERSION
                ),
            });
        }
        Err(AgentError::Unavailable {
            detail: "anthropic adapter is a pinned stub in this act; no client is constructed"
                .to_owned(),
        })
    }
}
