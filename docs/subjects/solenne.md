# Subject record — Solenne

Bareback character run `solenne`. Subject: the estate's 3D
character Solenne (MoonDeep rig lineage). Census: firsthand by the
Solenne census lane 2026-12-20 (hashes computed this session; GLB
JSON parsed by the lane's own script). Intake form:
`MeshRigPackage` (rig of record).

**Canonical artefacts of record:**

- Rig of record (hatch): `~/workspace/solenne-texture-fix-20261202/solenne_finished_reauthored_texfix.glb`
  — `e4f2b4c5873de957a9fdb74ed272825761ff91a4e924664dd1a87a0323d0df60`
  (adopted 2026-12-03; byte-identical copy in the lineage-cure seat)
- Spec of record (hatch): `~/workspace/moondeep-rigs-20261127/solenne_spec.json`
  — `824a38deaf7ca1d596e3ede3622177eaa710e7ea9572a5c64a12ee18e1828056`
  (format `moondeep-rig/1`). The foundry-format spec minted
  2026-12-01 is **record-only**: its primo home no longer exists.
- Canon lock: keeper portrait `portrait-solenne.png` (`e113c379…`,
  Owner ruling 2026-11-28).

## Per-class census (existence state at intake)

| Class | State | Evidence |
|---|---|---|
| mesh_geometry | CURRENT (rig of record), quality-gated | 8 meshes (Body/Hair/Outfit/OutfitEnd + 4 FaceKit). Known defects of record: split-orientation winding, 432 boundary + 126 nonmanifold edges. Lineage-cure candidate `6cfefb7a…` (hatch) gates PASS but was never Owner-admitted. Owner verdict 2026-12-13: faceted geometry is the binding constraint; Solenne is the remesh queue's first production subject |
| skeleton_rig | CURRENT | 54 `mixamorig:` joints; A10.1 bend battery on this artefact PASS 17/17 [R] |
| morphs_blendshapes | CURRENT in rig; spec list STALE | 61 Body + 51 FaceKit `Fac_*` targets in the rig (incl. gaze family, `Fac_Exp_Ahegao`, `Fac_Exp_Torogao`); the spec's morph list names only 36 (older MoonDeep generation) — spec drift of record |
| anatomy_parameters | CURRENT at spec level; MISSING in the artefact | `solenne_spec.json` carries the full section/radii/landmark surface + `bust_param {amp_canon 0.028, m_min 0.5, m_max 1.5}`. The GLB exposes NO body-shape parameters — every morph is facial; anatomy variation exists only by re-running the authoring spec |
| skin_materials | Layered: factor-only CURRENT in rig; textured successors STALE | Rig: 6 factor-only materials, no texture slots, 1 embedded AO atlas (gate-(b) AO census PASS [R]). UV atlas `1c47e080…`, painted albedo `30a26f8f…` exist; the newest detail GLB `2fe235b4…` is **NOT KEEPER, class CONSTRUCTION** (Owner eye, 2026-12-13). Cure R4 (renderer AO frame) probe built, never run |
| hair | CURRENT as mesh; no standalone system | `Solenne_Hair` mesh in every generation; spec `hair_style: braid`. No hair-card/strand artefact anywhere; dynamics only via the (missing) spring chain below |
| character_physics | **MISSING (record-only)** | T11 built+gated HairLock + Skirt0..5 chains (candidate `1b7b684d…`, sidecar `daf854e9…`) — **the primo seat is gone and no copy exists in any hatch seat**; exists only as hashes + a re-runnable plan in the record. Never Owner-admitted; no runtime solver consumes the sidecar format; no breast/jiggle chain was ever censused |
| expression_sets | PARTIAL | Expression content exists as individual morphs incl. two full-face presets-in-morph-form; NO named expression-set/preset artefact; the rule-10 expression gate was NOT RUN; T13 authored zero morph channels |
| character_animation | Mixed: rig carries none; newest candidates MISSING | All GLBs: 0 animations. T13 clip candidate (`solenne_idle`/`solenne_wave`, `42c00575…`) is record-only — its primo seat is gone, never admitted. MoonDeep-generation motion-clip JSONs on hatch target the older rig. Sable scene frozen clips verified present on primo bulk2 fixtures [F] |

## Blockers of record

Remesh queue (Solenne first; Owner ruling 2026-12-13) · three
unadmitted candidates, two of which now need re-derivation, not
admission (physics, animation) · cure R4 probe never run · spec
drift (36 vs 112 morphs; foundry-format successor record-only).

## Run state

Intake census recorded (this file). Residual: 9 unreconciled
classes — nothing is adapted/built/excluded yet; CURRENT classes
above are existence-verified, which is census evidence, not
reconciliation. Two classes (character_physics, and the newest
character_animation candidates) are record-only: their artefacts
no longer exist in any seat the census could find.
