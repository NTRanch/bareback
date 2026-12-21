# Subject record — Lana

Bareback character run `lana`. Subject: the estate's 3D character
Lana, seventh Fleet-A girl (D-654 parametric builder), identity
lock D-1482 (governing reference: design sheet #5 in the intake
seat, `a38bbeac…`). Census: firsthand by Pax 2026-12-20 (hashes
computed this session; GLB JSON parsed firsthand; lane records
marked [R]). Intake form: `MeshRigPackage` (rung-2 rig).

**Model of record:** rung-2 GLB, Owner-accepted 2026-11-28 as
"Lana's working rig basis" —
primo `~/.local/share/pax/lana-rung2-20261127/build/lana.glb`,
sha256 `f0310295ac1ffa1836e7ef8698e47753a74aff9a8c1dba0a424ffea116113cac`
(hatch copy: `~/workspace/lana-rung2-20261127/lana.glb`).
Lineage: rig v0 `e907d7fa…` (hatch `lana-rig-20261127/lana.glb`,
spec `lana_spec.json` `f444dc57…`) → rung-1 `78ef1c6e…` → rung-2.

## Per-class census (existence state at intake)

| Class | State | Evidence |
|---|---|---|
| mesh_geometry | CURRENT; successor candidate pending the eye | Rung-2 rig of record (4 meshes: Body/Hair/Outfit/OutfitEnd). Retopo successor `lana_retopo.glb` `db8670e5…` (hatch `lana-retopo-20261130/`) is built and packed but is "successor rig of record, pending the Owner's eye" — not admitted |
| skeleton_rig | CURRENT | 54 `mixamorig:` joints, 1 skin in every GLB parsed firsthand; hierarchy hash `3851eebd…` unchanged across v0→rung-2 [R] |
| morphs_blendshapes | CURRENT | 36 `Fac_*` targets in v0/rung-2 (incl. `Fac_Pupil_Heart`); retopo GLB carries 79 first-primitive targets firsthand |
| anatomy_parameters | CURRENT; dial candidate unadmitted | `lana_spec.json` — full section/radii/face-landmark surface + `bust_param {amp_canon 0.028, m_min 0.5, m_max 1.5}` (same spec family as Solenne's). Proportion dials candidate (`Bust_Proportion`/`Hip_Proportion` keys, dial 0 = admitted proportions, 1.0 = design fractions 0.393 H) gates PASS — candidate for the Owner's eye, never a replacement of the admitted rig [R: lana-proportion-dials-20261129] |
| skin_materials | CURRENT in the artefacts | 2 materials in v0/rung-2 GLBs, 22 in the retopo GLB (parsed firsthand). No standalone materials/texture lane of record was found in the censused seats |
| hair | CURRENT as mesh | `Lana_Hair` mesh in every GLB; rung-3 lineage note records hair ADMITTED while the face sculpt was not [R: lana-retopo-20261130] |
| character_physics | **MISSING in the censused seats** | No spring/physics artefact or record found in any censused Lana seat (rig, tranches, dials, retopo, model-animation census). Her animation programme is clip-driven; no R-6 spring derivation for Lana appears in the records read |
| expression_sets | CURRENT | The exact 36-name fleet `Fac_` set incl. heart-pupil; expression-set review sheet of record (hatch `lana-expression-set-review/LANA-EXPRESSION-SET-sheet.png`); expression content exercised across the tranche clip arcs [R] |
| character_animation | CURRENT (clip library, not GLB-embedded) | GLBs carry 0 animations; her animation lives in the frozen motion-clip library: 72 frozen clip files censused by the model-animation lane [R], 32 calibrated reaction clips (rev 2) + 3 act clips (tranche 1), 5 tranche-2 clips in `torogao-motion-clip/2` at 24 fps with loop closure 0.0; clips bind to the rig by construction (hierarchy definition censused from Fleet-A GLBs) |

## Blockers of record

Retopo successor awaits the Owner's eye (admission) · proportion
dials candidate likewise unadmitted · no physics/spring artefact
exists · the model-animation lane's focus (smoothing) is a quality
programme over the clip library, not an artefact gap in the census.

## Run state

Intake census recorded (this file). Residual: 9 unreconciled
classes — nothing is adapted/built/excluded yet; CURRENT classes
above are existence-verified, which is census evidence, not
reconciliation.
