# Subject record — Prima (canonical subject of record)

Bareback character run `prima`. Subject: the estate's canonical 3D
character, Fleet-B canonical base, template v2 (frozen 2026-11-25).
Census: firsthand by the Prima census lane 2026-12-20 (hashes
computed on primo this run; record claims marked [R] in its report,
hatch `~/workspace/prima-canonical-base-20261124/` lineage).
Intake form: `MeshRigPackage` (canonical base template).

**Canonical artefacts of record** (primo
`~/.local/share/pax/prima-canonical-base-20261124/base-template-v2/`):

- Chassis blend `chassis/prima-base-rung6.blend` —
  `c0f1ef27e04228c2d9313d27ee30bb8d675354a04805edebdc0a3d2e6bbe7044`
- GLB `export/prima-rung6.glb` —
  `e69238927552df6701622733fa1bf6de0b81b4a0314feb667d6b512435d37c77`
- VRM `export/prima-rung6.vrm` —
  `dea1873a9a6f6d9b7342a81f243d3479b9968fd6055e473a9d2fd15b4a9da5d8`
- Spec of record `spec/spec-body-default.json` — sha256 `70d60c6b…`
  (primo template copy governs; the hatch evidence copy differs).

⚠️ Two other lineages are NOT this subject: the Fleet-A shipped rig
(primo `torogao-models-20261104/prima/prima.glb`) and the VRM trial
lineage (banked to HF `NiceThoughtsRanch/prima-vrm-trial-continuation`
2026-12-19, local seats deleted).

## Per-class census (existence state at intake)

| Class | State | Evidence |
|---|---|---|
| mesh_geometry | CURRENT | GLB parsed firsthand: 277 meshes, 20 `Prima_Body_*` parts + FacePlate + FaceKit + garments; 37,863 verts [R] |
| skeleton_rig | CURRENT | 162 joints in the GLB skin; A10.1 bend battery 5/5 PASS, weight leak 0.0% (after two Rule-13 instrument re-issues) [R] |
| morphs_blendshapes | CURRENT | FacePlate 49 morph targets firsthand; FaceKit 6–30/part; panel bar 56/56 at R6 [R] |
| anatomy_parameters | CURRENT, one sub-item MISSING | 16 `pb_*` sliders + 4 `pb_softness_*`, realised as `Body_*` keys, fingerprint-identical at defaults [R]. **Labia: missing by design finding** (deferred authored geometry, PARAMETRIC-BODY §0.3.2). Residual: `check_body` 33/34 (thigh-band composition) open as procedure |
| skin_materials | CURRENT, quality residuals | 20 materials in the export; face atlas/SDF pinned by the 2026-12-14 census. R7 residuals: mouth/iris paint reads open; Owner-directed paint pass outstanding |
| hair | **STALE** | Canonical hair = 213 near-identical closed lofts; paint pass REJECTED at the Owner's eye 2026-11-26; geometry successor (`stage5-hairgeom`, `7945756f…`) exists primo-side but was never frozen into a template v3 |
| character_physics | CURRENT as data | 26 spring chains, R6 springs gate 0 fails; `springs/rung6-springs.json` is the tuning of record; the `.ron` export is consumer-side approximation [R] |
| expression_sets | CURRENT on base; advances unmerged | 56-key `Fac_*` panel + expression map in the template. The channel+gaze lane's 18 channels + gaze sit on the stage5 integfix candidate, NOT in frozen v2; the h-6 eye cure's primo seat could not be found this census (hatch verdict pack survives) |
| character_animation | **STALE / fragmented** | Canonical GLB/VRM carry **0 animations** — animation was never in the template freeze. Base clips exist primo-side as evidence (~21.1 GB); production scenes (2026-12-16) were NEITHER PASSES at the Owner's eye; finger articulation NOT-FEASIBLE-ON-THIS-MESH [R]; finger-flex v6 unverified |

## Blockers of record

R8 engine parity never ran (loader prerequisites open) · hair
successor unfrozen · Owner paint pass outstanding · in-motion gate
rows for Prima's own clips not closed by name · production
animation eye-failed.

## Run state

Intake census recorded (this file). Residual: 9 unreconciled
classes — nothing is adapted/built/excluded yet; CURRENT classes
above are existence-verified, which is census evidence, not
reconciliation. First fitting subject for the humanoit tooling lane
(SK-0687 workflow) tonight, per the Owner's commission.
