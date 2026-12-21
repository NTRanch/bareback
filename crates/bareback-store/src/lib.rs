//! Bareback store: an append-only, hash-chained JSONL event log with
//! deterministic replay and atomic snapshots.
//!
//! Each event carries the SHA-256 of the previous event's canonical
//! record; loading verifies the whole chain before any replay, so a
//! tampered or truncated log fails loudly instead of replaying into a
//! plausible-looking state.

use bareback_core::character::{AnimEvidence, CharacterCensus, CharacterRun};
use bareback_core::{Census, PlayEvidence, Run, RunState, Stage};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// A state-changing fact about a run. Replay applies these in order;
/// stage advances recorded here were produced by `bareback-core`'s
/// `decide()` at append time (the store records, the core decides).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunEvent {
    Created {
        run: Box<Run>,
    },
    CensusReplaced {
        run_id: String,
        census: Census,
    },
    StageAdvanced {
        run_id: String,
        from: Stage,
        to: Stage,
    },
    Blocked {
        run_id: String,
        blocker_id: String,
    },
    GateFailed {
        run_id: String,
        stage: Stage,
    },
    PlayEvidenceRecorded {
        run_id: String,
        evidence: PlayEvidence,
    },
    Closed {
        run_id: String,
    },
    Aborted {
        run_id: String,
    },
    /// A character-creation profile event (bareback-core::character).
    Character(CharacterRunEvent),
}

impl RunEvent {
    #[must_use]
    pub fn run_id(&self) -> &str {
        match self {
            RunEvent::Created { run } => &run.id,
            RunEvent::CensusReplaced { run_id, .. }
            | RunEvent::StageAdvanced { run_id, .. }
            | RunEvent::Blocked { run_id, .. }
            | RunEvent::GateFailed { run_id, .. }
            | RunEvent::PlayEvidenceRecorded { run_id, .. }
            | RunEvent::Closed { run_id }
            | RunEvent::Aborted { run_id } => run_id,
            RunEvent::Character(e) => e.run_id(),
        }
    }
}

/// A state-changing fact about a character run. Replay applies
/// these in order; stage advances recorded here were produced by
/// `bareback-core::character`'s gates at append time (the store
/// records, the core decides).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterRunEvent {
    Created {
        run: Box<CharacterRun>,
    },
    CensusReplaced {
        run_id: String,
        census: CharacterCensus,
    },
    StageAdvanced {
        run_id: String,
        from: Stage,
        to: Stage,
    },
    Blocked {
        run_id: String,
        blocker_id: String,
    },
    GateFailed {
        run_id: String,
        stage: Stage,
    },
    AnimEvidenceRecorded {
        run_id: String,
        evidence: AnimEvidence,
    },
    Closed {
        run_id: String,
    },
    Aborted {
        run_id: String,
    },
}

impl CharacterRunEvent {
    #[must_use]
    pub fn run_id(&self) -> &str {
        match self {
            CharacterRunEvent::Created { run } => &run.id,
            CharacterRunEvent::CensusReplaced { run_id, .. }
            | CharacterRunEvent::StageAdvanced { run_id, .. }
            | CharacterRunEvent::Blocked { run_id, .. }
            | CharacterRunEvent::GateFailed { run_id, .. }
            | CharacterRunEvent::AnimEvidenceRecorded { run_id, .. }
            | CharacterRunEvent::Closed { run_id }
            | CharacterRunEvent::Aborted { run_id } => run_id,
        }
    }
}

/// One log line: sequence, event, and the chain hashes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventRecord {
    pub seq: u64,
    pub event: RunEvent,
    pub prev_hash: String,
    pub hash: String,
}

#[derive(Debug)]
pub enum StoreError {
    Io(io::Error),
    Json(serde_json::Error),
    ChainBroken { seq: u64, detail: String },
    UnknownRun { run_id: String },
    OutOfOrder { detail: String },
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::Io(e) => write!(f, "store I/O: {e}"),
            StoreError::Json(e) => write!(f, "store JSON: {e}"),
            StoreError::ChainBroken { seq, detail } => {
                write!(f, "hash chain broken at seq {seq}: {detail}")
            }
            StoreError::UnknownRun { run_id } => write!(f, "unknown run {run_id}"),
            StoreError::OutOfOrder { detail } => write!(f, "event out of order: {detail}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(e: io::Error) -> Self {
        StoreError::Io(e)
    }
}

impl From<serde_json::Error> for StoreError {
    fn from(e: serde_json::Error) -> Self {
        StoreError::Json(e)
    }
}

pub type Result<T> = std::result::Result<T, StoreError>;

fn hash_record(seq: u64, prev_hash: &str, event: &RunEvent) -> Result<String> {
    let mut hasher = Sha256::new();
    hasher.update(seq.to_be_bytes());
    hasher.update(prev_hash.as_bytes());
    hasher.update(serde_json::to_vec(event)?);
    Ok(format!("{:x}", hasher.finalize()))
}

/// An append-only event log backed by one JSONL file.
#[derive(Debug)]
pub struct EventLog {
    path: PathBuf,
    records: Vec<EventRecord>,
}

impl EventLog {
    /// Open (or create) a log at `path`, verifying the chain of any
    /// existing content before returning.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let mut records = Vec::new();
        if path.exists() {
            let text = fs::read_to_string(&path)?;
            for line in text.lines() {
                if line.trim().is_empty() {
                    continue;
                }
                let record: EventRecord = serde_json::from_str(line)?;
                records.push(record);
            }
            verify_chain(&records)?;
        }
        Ok(Self { path, records })
    }

    #[must_use]
    pub fn records(&self) -> &[EventRecord] {
        &self.records
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append one event, extending the hash chain and flushing the
    /// line before returning its record.
    pub fn append(&mut self, event: RunEvent) -> Result<EventRecord> {
        let seq = u64::try_from(self.records.len()).unwrap_or(u64::MAX);
        let prev_hash = self
            .records
            .last()
            .map_or_else(|| "GENESIS".to_owned(), |r| r.hash.clone());
        let hash = hash_record(seq, &prev_hash, &event)?;
        let record = EventRecord {
            seq,
            event,
            prev_hash,
            hash,
        };
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{}", serde_json::to_string(&record)?)?;
        file.sync_all()?;
        self.records.push(record.clone());
        Ok(record)
    }

    /// Replay every event for `run_id`, rebuilding its state
    /// deterministically. The same log always replays to the same run.
    pub fn replay(&self, run_id: &str) -> Result<Run> {
        let mut run: Option<Run> = None;
        for record in &self.records {
            if record.event.run_id() != run_id {
                continue;
            }
            match &record.event {
                RunEvent::Created { run: created } => {
                    run = Some((**created).clone());
                }
                RunEvent::CensusReplaced { census, .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "census replaced before creation".to_owned(),
                    })?;
                    r.census = census.clone();
                }
                RunEvent::StageAdvanced { from, to, .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "stage advanced before creation".to_owned(),
                    })?;
                    if r.stage != *from || to != &from.next().unwrap_or(*from) {
                        return Err(StoreError::OutOfOrder {
                            detail: format!("stage jump {from} -> {to} at run stage {}", r.stage),
                        });
                    }
                    r.stage = *to;
                    r.state = RunState::Running;
                }
                RunEvent::Blocked { blocker_id, .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "blocked before creation".to_owned(),
                    })?;
                    r.state = RunState::Blocked {
                        blocker_id: blocker_id.clone(),
                    };
                }
                RunEvent::GateFailed { stage, .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "gate failed before creation".to_owned(),
                    })?;
                    r.state = RunState::GateFailed { stage: *stage };
                }
                RunEvent::PlayEvidenceRecorded { evidence, .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "play evidence before creation".to_owned(),
                    })?;
                    r.play_evidence = Some(evidence.clone());
                }
                RunEvent::Closed { .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "closed before creation".to_owned(),
                    })?;
                    r.state = RunState::Closed;
                }
                RunEvent::Aborted { .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "aborted before creation".to_owned(),
                    })?;
                    r.state = RunState::Aborted;
                }
                RunEvent::Character(_) => {}
            }
        }
        run.ok_or_else(|| StoreError::UnknownRun {
            run_id: run_id.to_owned(),
        })
    }

    /// Write an atomic snapshot of the replayed state: serialise to a
    /// sibling temp file, flush, then rename over the target, so a
    /// crash never leaves a half-written snapshot.
    pub fn write_snapshot(&self, run_id: &str, snapshot_path: impl AsRef<Path>) -> Result<PathBuf> {
        let run = self.replay(run_id)?;
        let target = snapshot_path.as_ref().to_path_buf();
        let tmp = target.with_extension("json.tmp");
        let mut file = fs::File::create(&tmp)?;
        file.write_all(serde_json::to_string_pretty(&run)?.as_bytes())?;
        file.sync_all()?;
        fs::rename(&tmp, &target)?;
        Ok(target)
    }

    /// Replay every character event for `run_id`, rebuilding the
    /// character run deterministically. Game events are ignored.
    pub fn replay_character(&self, run_id: &str) -> Result<CharacterRun> {
        let mut run: Option<CharacterRun> = None;
        for record in &self.records {
            let RunEvent::Character(event) = &record.event else {
                continue;
            };
            if event.run_id() != run_id {
                continue;
            }
            match event {
                CharacterRunEvent::Created { run: created } => {
                    run = Some((**created).clone());
                }
                CharacterRunEvent::CensusReplaced { census, .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "character census replaced before creation".to_owned(),
                    })?;
                    r.census = census.clone();
                }
                CharacterRunEvent::StageAdvanced { from, to, .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "character stage advanced before creation".to_owned(),
                    })?;
                    if r.stage != *from || to != &from.next().unwrap_or(*from) {
                        return Err(StoreError::OutOfOrder {
                            detail: format!(
                                "character stage jump {from} -> {to} at run stage {}",
                                r.stage
                            ),
                        });
                    }
                    r.stage = *to;
                    r.state = RunState::Running;
                }
                CharacterRunEvent::Blocked { blocker_id, .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "character blocked before creation".to_owned(),
                    })?;
                    r.state = RunState::Blocked {
                        blocker_id: blocker_id.clone(),
                    };
                }
                CharacterRunEvent::GateFailed { stage, .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "character gate failed before creation".to_owned(),
                    })?;
                    r.state = RunState::GateFailed { stage: *stage };
                }
                CharacterRunEvent::AnimEvidenceRecorded { evidence, .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "animation evidence before creation".to_owned(),
                    })?;
                    r.anim_evidence = Some(evidence.clone());
                }
                CharacterRunEvent::Closed { .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "character closed before creation".to_owned(),
                    })?;
                    r.state = RunState::Closed;
                }
                CharacterRunEvent::Aborted { .. } => {
                    let r = run.as_mut().ok_or_else(|| StoreError::OutOfOrder {
                        detail: "character aborted before creation".to_owned(),
                    })?;
                    r.state = RunState::Aborted;
                }
            }
        }
        run.ok_or_else(|| StoreError::UnknownRun {
            run_id: run_id.to_owned(),
        })
    }

    /// Write an atomic snapshot of the replayed character state,
    /// with the same temp-file + rename discipline as
    /// [`EventLog::write_snapshot`].
    pub fn write_character_snapshot(
        &self,
        run_id: &str,
        snapshot_path: impl AsRef<Path>,
    ) -> Result<PathBuf> {
        let run = self.replay_character(run_id)?;
        let target = snapshot_path.as_ref().to_path_buf();
        let tmp = target.with_extension("json.tmp");
        let mut file = fs::File::create(&tmp)?;
        file.write_all(serde_json::to_string_pretty(&run)?.as_bytes())?;
        file.sync_all()?;
        fs::rename(&tmp, &target)?;
        Ok(target)
    }
}

fn verify_chain(records: &[EventRecord]) -> Result<()> {
    let mut prev = "GENESIS".to_owned();
    for (idx, record) in records.iter().enumerate() {
        if record.seq != idx as u64 {
            return Err(StoreError::ChainBroken {
                seq: record.seq,
                detail: format!("expected seq {idx}"),
            });
        }
        if record.prev_hash != prev {
            return Err(StoreError::ChainBroken {
                seq: record.seq,
                detail: "prev_hash does not match the previous record".to_owned(),
            });
        }
        let expect = hash_record(record.seq, &record.prev_hash, &record.event)?;
        if expect != record.hash {
            return Err(StoreError::ChainBroken {
                seq: record.seq,
                detail: "record hash mismatch".to_owned(),
            });
        }
        prev = record.hash.clone();
    }
    Ok(())
}
