# bareback

Bareback is NTRanch's deterministic harness for reverse-engineering a
shipped game and rebuilding it clean-room. It is not another extraction
engine: fathom remains the rung executor, fleet lanes remain the
judgement, and the local model remains a gated proposer. Bareback owns
the workflow contract around them.

## What is built in this act (Phases 1–2)

- `bareback-core` — the workflow state machine (S0 intake census → S1
  extraction → S2 verification → S3 adaptation → S4 clean-room build →
  S5 play gate → S6 closure census → CLOSED), the pure `decide()` gate,
  and the census algebra. No I/O. A stage cannot exit, and a run cannot
  close, while any in-scope artefact class is unreconciled; every
  status report carries its residual line mechanically.
- `bareback-store` — an append-only, hash-chained JSONL event log with
  deterministic replay and atomic snapshots.
- `bareback-mcp` — the precision MCP layer: per-run tool manifests
  pinning the server version and a hash of its tools/list, an
  **availability gate** (a rung plan may only name tools the deployed
  server's card actually enumerates), schema-checked invocations,
  digest logging, refusal-class routing, a driver-enforced ban on
  byte-identical retries, and the fleet's 30 s synchronous ceiling
  (longer work returns a brokered/Tasks handle, never a blocking call).
- `bareback-skills` — skills-over-MCP pins (name + version + per-file
  SHA-256 digests) resolved through a gunsmith SEP-2640 source, with any
  fallback recorded in the run.
- `bareback-sched` — the stage DAG, parallel sync/async agent fan-out,
  and the broker client: heavy compute is submitted only as discrete
  brokered jobs with bounded attempts; the broker slot is never held
  across agent think-time.
- `bareback-agents` — the `AgentPort` trait with lane and local
  adapters. The local adapter serves SK-0642-style comprehension
  proposals only, behind an execution gate; its `num_ctx` is bound to
  8192 in the adapter's types, its self-reported confidence label is
  discarded (the lane rubric computes the recorded confidence), and it
  has no write path to the census and no keeper/exclusion calls.
- `bareback-anthropic` — the Anthropic Rust SDK (`anthropic = "=0.3.0"`)
  isolated in one pinned stub crate behind `AgentPort`. No API spend:
  API labour is an optional, per-run Owner-authorised accelerant only.
- `bareback` (CLI) — human verbs (`new-run`, `report`, `backlog`,
  `manifest-check`) with `--json` on the machine surface.

## NSFW content classes are first-class

The named NSFW taxonomy is first-class in every title census — never
folded into generic assets/audio/code/text buckets, and each class
reconciles individually with a named adaptation hand-off into a skill,
a tool in an existing NSFW MCP, or an MCP update proposal filed to the
owning programme:

- sex-act **animations** → the owning engine's animation tooling
  (torogao first), as deterministic rig/curve data;
- sex-act **sound** (voice/SFX/music tied to those scenes) → the
  owning audio tooling/MCP surface;
- sex-act **mechanics** → a documented clean-room-implementable
  specification — including its named sub-classes: orgasm mechanics
  by anatomy (**vaginal**, **clitoral**, **breast/milking**, **anal**,
  with squirting behaviour under the relevant sub-class) and
  **successive-orgasm state chains** (corruption / mind-break
  counters, thresholds, transitions, downstream effects);
- **sex dialogue**, **world creation**, **character creation**,
  **jiggle physics** (parameter sets + behaviour specs), **expression
  systems** (ahegao/orgasm rigs, frames, and state logic), and
  **sex toy use** (item definitions + interaction bindings);
- **hypnosis mechanics** (induction/control state machines and
  progression), **hypnosis effects** (trance and post-hypnotic
  presentations, trigger/response bindings), and **hypnosis
  dialogue** where distinct from sex dialogue.

§3 discipline binds: these classes are extracted only from titles
CLEARED of record with established-adult casts.

## Seeded blocker backlog

The capability evaluation's gap register seeds the improvement loop's
first backlog (see `bareback-core`'s backlog module): S-1 (the landing
queue — ~20 gated rungs exist only on unpushed branches; the
availability gate is the mechanical cure at plan time) and S-4 (the
rpyc Py2-era refusal class) are active blockers; S-2/S-3 (Maji_Iki
critical-path items) are carried as references to the lanes that own
them, not duplicated.

## Gates

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Phase 3 (improvement loop + the AnTT differential study of `decide()`)
and Phase 4 (proof title) are separate acts.
