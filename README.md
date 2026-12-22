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
  The client re-verifies its pinned manifest against the transport's
  re-reported card before every call when the transport can re-report
  one, so a mid-run surface swap is a `SurfaceChanged` blocker through
  the call path (grill cure, 2026-12-21). The ceiling itself is a
  transport contract — sync transports self-bound at 30 s and
  return `Pending` for longer work — with the client's post-hoc
  elapsed check as the honesty net.
- `bareback-skills` — skills-over-MCP pins (name + per-file SHA-256
  digests; a version is pinned and verified only when the serving
  surface reports one — estate frontmatter carries none today)
  resolved through a gunsmith SEP-2640 source, with any fallback
  recorded in the run. As built (grill, 2026-12-21): `SkillSource` is
  a trait with test-proven pin semantics; a production gunsmith
  SEP-2640 client and a concrete hatch-authoring-set source are not
  yet built (BB-S6), and a resolution is recorded in the returned
  `ResolvedSkill` value, not yet persisted into the run's event log
  (BB-S7).
- `bareback-sched` — the stage DAG, parallel sync/async agent fan-out,
  and the broker client: heavy compute is submitted only as discrete
  brokered jobs with bounded attempts; the broker slot is never held
  across agent think-time. As built (grill, 2026-12-21):
  `BrokerClient` is a trait with test-proven submission discipline
  (same job identity across a round, so the waiter-age anchor cannot
  lapse); a production client for the primo heavy broker is not yet
  built (BB-S6). Declared peaks are validated (≥ 1 GiB) at
  submission.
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
  `manifest-check`, `advance`, `close`) with `--json` on the machine
  surface. `advance` / `close` consult the gate and persist the
  outcome (`StageAdvanced` / `GateFailed` / `Closed`) — the stage
  lifecycle is driven through the CLI, not only from tests (grill
  cure, 2026-12-21).
- The **intake gate** (`bareback-core::intake`) — the ntranch rule
  pack folded in from the dissolved pratique server (2026-12-21):
  six enforce-mode checks (cast law, owner name rule, blocklist,
  lane stamp, two-model canon, license record) over text and asset
  subjects, decided by a pure `decide()` port of pratique's engine.
  Pack data is embedded from `crates/bareback-core/pack/ntranch/`,
  byte-identical to the pack's last installed home, with per-file
  SHA-256 provenance; the pack's 2026-12-09 audit log is preserved
  there as its record. CLI verbs: `check-text <lane> <kind> <text …>`
  and `check-asset <lane> <asset|upload> <stamp|-> <character|->`
  `<family|-> [model …]` (deny exits 1, naming the reason codes).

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
backlog (see `bareback-core`'s backlog module): S-1 (the landing
queue — 20 gated rungs exist only on unpushed branches, probed by
name against the deployed 0.9.12 card; the availability gate is the
mechanical cure at plan time) and S-4 (the rpyc Py2-era refusal
class) are active blockers. The Maji_Iki references have moved:
S-3's blocker was addressed by the 0.551 adaptation landing
(torogao `d2038c3`, 2026-12-20), and S-2's title-level need was met
by the Maji lanes (its general rung remains branch-only, under
S-1). S-5 — a stale primo copy of the skill-trust registry, found
by the loop's own grill — is carried as a reference to the skill
programme's sync discipline. The loop's record lives in the design
seat (hatch `~/workspace/re-harness-20261220/LOOP-RECORD.md`);
census subclass conventions and rung availability live in
`docs/rung-table.md`.

## Gates

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Phase 3 (improvement loop + the AnTT differential study of `decide()`)
and Phase 4 (proof title) are separate acts.
