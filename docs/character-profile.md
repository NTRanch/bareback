# Character-creation profile

Bareback's second run type: the subject is a 3D character, not a
game. Design of record: hatch
`~/workspace/re-harness-20261220/CHARACTER-PROFILE-DESIGN.md`
(Owner commission + humanoit coupling, 2026-12-20).

- Code: `bareback-core::character` (run type, census, pure gates),
  character events on the shared store log
  (`bareback-store::CharacterRunEvent`, `replay_character`), CLI
  verbs `new-character-run` / `character-report`.
- Census: nine named classes — `mesh_geometry`, `skeleton_rig`,
  `morphs_blendshapes`, `anatomy_parameters`, `skin_materials`,
  `hair`, `character_physics`, `expression_sets`,
  `character_animation`. There is no generic bucket; every named
  class reconciles only with an admissible hand-off, and subclasses
  inherit their parent's hand-off kinds.
- The `anatomy_parameters` class carries a per-run parameter census
  (`AnatomyParameterCensus`): the class cannot reconcile with an
  empty census or with any enumerated parameter unreconciled. The
  census vocabulary is the versioned seed list in
  `docs/character-parameters.md` (design note §9.2, ruled
  2026-12-20): censuses are constructed against it
  (`AnatomyParameterCensus::seeded`) and the gates refuse anything
  outside it.
  Parameters carry humanoit's shape — a range and a neutral (its
  height is cm 145–210, neutral 173; its proportion sliders are
  −100…+100 offsets) — and the census carries its analytic coupling
  guards as named data (`AnatomyCoupling`: socket protection, foot
  counter-translation, pose-layer clearance; the factory evaluates
  them, the gate carries them).

## Humanoit fold (ADAPTATION-MAP families as subclasses)

The humanoit lane's ADAPTATION-MAP (hatch
`~/workspace/humanoit-re-20261220/ADAPTATION-MAP.md`) classes ride as
`Custom` subclasses of the nine named classes, inheriting hand-off
kinds:

| MAP class | Subclass |
|---|---|
| A1 stature-frame / A2 torso / A3 limbs / A4 head-neck / A5 contours | `anatomy_parameters.stature_frame` / `.torso` / `.limbs` / `.head_neck` / `.contours` |
| B1 face identity panel (the Fac_ morph panel) | `morphs_blendshapes.face_panel` |
| B2 landmark registration / B3 volume agreement / B4 two-direction surface agreement | `mesh_geometry.landmark_registration` / `.volume_agreement` / `.surface_agreement` |
| B5 expression integrity / B6 sub-part forms | `expression_sets.expression_integrity` / `.sub_part_forms` |
| C1 hands / C2 feet / C3 nail plates / C4 toe gaps | `mesh_geometry.hands` / `.feet` / `.nail_plates` / `.toe_gaps` |
| D1 surface smoothing | `skin_materials.smoothing` |
| D2 hair groom | `hair.groom` |
| D3 stylization split (shape/head/fill recorded independently) | a census-record discipline on the run, not a class: the three choices are separate fields of the character's spec record, so a fill change cannot masquerade as an anatomy change |

The MAP's process classes (E1 evidence set, E2 probe log, E3
verdict) are run-record disciplines, not artefact classes: the
evidence set and probe log ride the run's evidence digests, and the
E3 verdict language (Pass / Rework / Unverified — measurements are
evidence, never a likeness percentage) is the language of the
verification stage's records.
- Closure requires the animation gate: native-Linux evidence of the
  rebuilt character driven through its rig (session record + clip
  digests). Stills-only, external-viewer, and harness-replay
  evidence are refused by construction.
