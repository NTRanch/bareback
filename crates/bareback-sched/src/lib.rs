//! Bareback scheduler: the stage DAG, parallel agent fan-out in sync
//! and async modes (one state machine, different waiters), and the
//! broker client.
//!
//! Heavy compute is submitted only as discrete brokered jobs with
//! bounded attempts per round; broker refusals are waits, not
//! failures; waiter-age anchors are the job's identity across
//! resubmissions (the scheduler never mints a fresh job id to retry —
//! that is what lapsed waiter priority in the SK-0552 lesson). The
//! broker slot is never held across agent think-time: this API submits
//! a job and returns a handle; no agent callback runs inside it.

use bareback_core::Stage;
use serde::{Deserialize, Serialize};
use std::sync::mpsc;
use std::thread::JoinHandle;

/// One node of the stage DAG.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskNode {
    pub id: String,
    pub stage: Stage,
    pub kind: TaskKind,
    pub depends_on: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskKind {
    Agent,
    Compute,
}

/// The fixed stage DAG for one run: stages in order, each depending on
/// the previous stage's exit gate, with S3 adaptation fanning out per
/// artefact class (the classes reconcile in parallel; the gate joins
/// them).
#[must_use]
pub fn stage_dag(run_id: &str, adaptation_classes: &[String]) -> Vec<TaskNode> {
    let mut nodes = Vec::new();
    let mut prev: Option<String> = None;
    for stage in Stage::ALL {
        if stage == Stage::S3Adaptation && !adaptation_classes.is_empty() {
            let mut class_nodes = Vec::new();
            for class in adaptation_classes {
                let id = format!("{run_id}:s3:{class}");
                class_nodes.push(id.clone());
                nodes.push(TaskNode {
                    id,
                    stage,
                    kind: TaskKind::Agent,
                    depends_on: prev.iter().cloned().collect(),
                });
            }
            // A join node carries the stage's identity for dependents.
            let join = format!("{run_id}:{}", stage.label());
            nodes.push(TaskNode {
                id: join.clone(),
                stage,
                kind: TaskKind::Agent,
                depends_on: class_nodes,
            });
            prev = Some(join);
            continue;
        }
        let id = format!("{run_id}:{}", stage.label());
        nodes.push(TaskNode {
            id: id.clone(),
            stage,
            kind: if stage == Stage::S4CleanRoomBuild {
                TaskKind::Compute
            } else {
                TaskKind::Agent
            },
            depends_on: prev.iter().cloned().collect(),
        });
        prev = Some(id);
    }
    nodes
}

/// How the caller waits. Sync: the call returns when the batch does.
/// Async: the batch runs on owned threads; the caller polls or joins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitMode {
    Sync,
    Async,
}

/// Run `tasks` with at most `max_parallel` in flight, in Sync mode:
/// blocks until every task has finished and returns all outputs in
/// task order. Panics inside a task propagate as task failures, never
/// as scheduler crashes.
pub fn run_sync<T, F>(tasks: Vec<T>, max_parallel: usize, work: F) -> Vec<Result<String, String>>
where
    T: Send + 'static,
    F: Fn(T) -> Result<String, String> + Send + Sync + 'static,
{
    let batch = run_async(tasks, max_parallel, work);
    batch.finish()
}

/// Start `tasks` in Async mode and return the batch handle at once.
pub fn run_async<T, F>(tasks: Vec<T>, max_parallel: usize, work: F) -> AsyncBatch
where
    T: Send + 'static,
    F: Fn(T) -> Result<String, String> + Send + Sync + 'static,
{
    assert!(max_parallel >= 1, "max_parallel must be at least 1");
    let (tx, rx) = mpsc::channel::<(usize, Result<String, String>)>();
    let work = std::sync::Arc::new(work);
    let total = tasks.len();
    // Bounded fan-out: a simple wave scheduler. Each wave runs at most
    // max_parallel threads; outputs are collected by original index.
    let mut handles: Vec<JoinHandle<()>> = Vec::new();
    let mut indexed: Vec<(usize, T)> = tasks.into_iter().enumerate().collect();
    let mut waves: Vec<Vec<(usize, T)>> = Vec::new();
    while !indexed.is_empty() {
        let rest = indexed.split_off(max_parallel.min(indexed.len()));
        waves.push(indexed);
        indexed = rest;
    }
    for wave in waves {
        let wave_tx = tx.clone();
        let wave_work = work.clone();
        handles.push(std::thread::spawn(move || {
            let mut inner = Vec::new();
            for (idx, task) in wave {
                let w = wave_work.clone();
                let t = wave_tx.clone();
                inner.push(std::thread::spawn(move || {
                    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| w(task)))
                        .unwrap_or_else(|_| Err("task panicked".to_owned()));
                    let _ = t.send((idx, out));
                }));
            }
            for h in inner {
                let _ = h.join();
            }
        }));
    }
    drop(tx);
    AsyncBatch {
        rx,
        handles,
        total,
        received: Vec::new(),
    }
}

/// An in-flight async batch. `poll` drains whatever has finished
/// without blocking; `finish` joins everything.
pub struct AsyncBatch {
    rx: mpsc::Receiver<(usize, Result<String, String>)>,
    handles: Vec<JoinHandle<()>>,
    total: usize,
    received: Vec<(usize, Result<String, String>)>,
}

impl AsyncBatch {
    /// Non-blocking drain of completed outputs.
    pub fn poll(&mut self) -> usize {
        let mut n = 0;
        while let Ok(item) = self.rx.try_recv() {
            self.received.push(item);
            n += 1;
        }
        n
    }

    #[must_use]
    pub fn is_done(&self) -> bool {
        self.received.len() >= self.total
    }

    /// Join all waves and return outputs in task order.
    pub fn finish(mut self) -> Vec<Result<String, String>> {
        while let Ok(item) = self.rx.recv() {
            self.received.push(item);
        }
        for h in self.handles {
            let _ = h.join();
        }
        self.received.sort_by_key(|(idx, _)| *idx);
        self.received.into_iter().map(|(_, out)| out).collect()
    }
}

/// A discrete heavy-compute job. The only shape the broker client
/// accepts: identity (waiter-age anchor), class, declared peak.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrokerJob {
    pub job_id: String,
    pub class: String,
    pub declared_peak_gib: u32,
    pub command_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrokerReply {
    Admitted {
        handle: String,
    },
    /// A refusal is a wait, not a failure (fairness queueing).
    Refused {
        reason: String,
    },
}

pub trait BrokerClient {
    fn submit(&mut self, job: &BrokerJob) -> BrokerReply;
}

/// The outcome of one bounded submission round.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrokerOutcome {
    Admitted {
        handle: String,
        attempts: usize,
    },
    /// The round's bounded budget was spent on refusals. The job id —
    /// and therefore its waiter-age anchor — is unchanged for the next
    /// round; resubmission never resets priority.
    RoundExhausted {
        attempts: usize,
        last_reason: String,
    },
}

/// Submit with a bounded number of attempts. `on_refusal` is invoked
/// per refusal (progress logging lives there); this function never
/// sleeps and never submits an unbounded loop.
pub fn submit_bounded(
    client: &mut dyn BrokerClient,
    job: &BrokerJob,
    max_attempts: usize,
    mut on_refusal: impl FnMut(usize, &str),
) -> BrokerOutcome {
    assert!(max_attempts >= 1, "a round must allow at least one attempt");
    assert!(
        job.declared_peak_gib >= 1,
        "a brokered job must declare a peak of at least 1 GiB (grill cure, 2026-12-21)"
    );
    let mut last_reason = String::new();
    for attempt in 1..=max_attempts {
        match client.submit(job) {
            BrokerReply::Admitted { handle } => {
                return BrokerOutcome::Admitted {
                    handle,
                    attempts: attempt,
                };
            }
            BrokerReply::Refused { reason } => {
                last_reason = reason.clone();
                on_refusal(attempt, &reason);
            }
        }
    }
    BrokerOutcome::RoundExhausted {
        attempts: max_attempts,
        last_reason,
    }
}
