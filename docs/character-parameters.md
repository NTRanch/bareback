# Character parameters — the anatomy seed list

The versioned seed vocabulary for bareback's character profile
(design of record: hatch
`~/workspace/re-harness-20261220/CHARACTER-PROFILE-DESIGN.md` §9.2,
**ruled by Pax 2026-12-20 23:20 PT** under the Owner's overnight
design-decision authority: the seed list is versioned data in this
repo, `decide()` enforces it, and the anatomy skill SK-0687
produces parameters in this vocabulary).

**Seed version 1 — 2026-12-20.** This file and the static seed
table in `bareback-core::character` (`ANATOMY_SEED_PARAMETERS` /
`ANATOMY_SEED_COUPLINGS`) are two copies of one list; the
consistency test in `crates/bareback-core/tests/character_seed.rs`
reads both and fails if they drift. Changing the seed means
changing both, in the same act.

## Conventions

- `kind` is the `AnatomyParameterKind` serde name in the code:
  `scalar`, `unit_interval`, `categorical`, `vector`, `curve`.
- `range` is `min..max` in the parameter's own units, or `—` where
  the source of record states no range.
- `neutral` is the parameter system's own neutral / locked
  default, or `—` where the value is per-subject data (the
  MoonDeep family: each subject's spec carries her own values;
  the vocabulary fixes the name and kind, not her measurements).
- A character run's anatomy census is constructed against this
  list (`AnatomyParameterCensus::seeded`). The gates refuse: a
  census parameter that is not in this vocabulary, a census
  parameter whose kind/range/neutral contradict this list, a
  census coupling that is not in this list (or that references a
  parameter outside this vocabulary), and — once the
  `anatomy_parameters` class is claimed reconciled — any missing
  seed parameter of a family the census claims (a family is
  claimed by enumerating at least one of its parameters).
- Every entry names its source. Nothing here is an invented
  anatomy: each parameter is one a source of record enumerates.

## Families

- `momentum` — humanoit's Momentum friendly controls
  (src/body/parameters.js), folded via the ADAPTATION-MAP
  (classes A1–A4). Offsets are −100..+100 about neutral 0, except
  `height` (cm, 145..210, neutral 173).
- `pb` — Prima's parametric-body catalogue (PARAMETRIC-BODY.md
  §1, hatch prima-canonical-base seat; spec of record
  `spec-body-default.json`, primo template copy governs). Every
  `pb_*` is a unit-interval slider mapped linearly onto its
  centimetre range; the neutral is the default's slider position
  `s₀` — Prima's locked/built value, per the catalogue's §1.0
  convention.
- `moondeep` — the MoonDeep rig spec surface shared by Lana and
  Solenne (format `moondeep-rig/1`; solenne_spec.json /
  lana_spec.json). Units are metres. Section/radii tables ride
  as `curve`; station triples and per-finger length sets as
  `vector`.
- `neckfit` — the face-side neck carrier named by ADAPTATION-MAP
  A4 (`neckFit`, length in mm, width in %).
- `lana_dials` — Lana's proportion-dial keys (candidate of
  record, lana-proportion-dials-20261129; dial 0 = the admitted
  proportions).

## Seed parameters

| name | family | kind | range | neutral | source |
|---|---|---|---|---|---|
| height | momentum | scalar | 145..210 | 173 | humanoit parameters.js, Body group |
| frame | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Body group |
| fullness | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Body group (asymmetric basis response, parameters.js id[0]) |
| muscle | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Body group |
| shoulders | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Torso group (MAP A2) |
| chest | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Torso group (MAP A2) |
| bust | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Torso group (MAP A2) |
| waist | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Torso group (MAP A2) |
| hips | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Torso group (MAP A2) |
| seat | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Torso group (MAP A2) |
| depth | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Torso group (MAP A2) |
| torsoLength | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Torso group (MAP A2) |
| legLength | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Legs group (MAP A3) |
| thighLength | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Legs group (MAP A3) |
| thighs | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Legs group (MAP A3) |
| knees | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Legs group (MAP A3) |
| calves | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Legs group (MAP A3) |
| ankles | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Legs group (MAP A3) |
| footLength | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Legs group (MAP A3) |
| footWidth | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Legs group (MAP A3) |
| arch | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Legs group (MAP A3) |
| armLength | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Arms group (MAP A3) |
| upperArms | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Arms group (MAP A3) |
| forearms | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Arms group (MAP A3) |
| wrists | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Arms group (MAP A3) |
| handSize | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Arms group (MAP A3; id[40]) |
| neckLength | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Head group (MAP A4) |
| neckWidth | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Head group (MAP A4) |
| headSize | momentum | scalar | -100..100 | 0 | humanoit parameters.js, Head group (MAP A4) |
| pb_areola_diameter | pb | unit_interval | 0..1 | 0.4 | PARAMETRIC-BODY §1.15 (2.0/3.2/5.0 cm) |
| pb_belly | pb | unit_interval | 0..1 | 0.3 | PARAMETRIC-BODY §1.11 (−1.5/0/+3.5 cm) |
| pb_bust_firmness | pb | unit_interval | 0..1 | 0.5 | PARAMETRIC-BODY §1.9 (dimensionless shape axis) |
| pb_bust_sag | pb | unit_interval | 0..1 | 0.6666666666666666 | PARAMETRIC-BODY §1.7 (apex z +1.5/0/…) |
| pb_bust_size | pb | unit_interval | 0..1 | 0.4 | PARAMETRIC-BODY §1.6 (apex projection −3.0/0/+4.5 cm) |
| pb_bust_size_ext | pb | unit_interval | 0..1 | 0 | PARAMETRIC-BODY §1.6 extension (Owner act 2026-12-01; zero at and below the pb_bust_size maximum) |
| pb_bust_spread | pb | unit_interval | 0..1 | 0.4444444444444444 | PARAMETRIC-BODY §1.8 (apex centre distance −2.0/default/+2.5 cm) |
| pb_glutes_projection | pb | unit_interval | 0..1 | 0.2222222222222222 | PARAMETRIC-BODY §1.4 (−1.0/default/+3.5 cm) |
| pb_glutes_size | pb | unit_interval | 0..1 | 0.3333333333333333 | PARAMETRIC-BODY §1.3 (radial −1.5/default/+3.0 cm) |
| pb_height_scale | pb | unit_interval | 0..1 | 0.44 | PARAMETRIC-BODY §1.12 (multiplier 0.94/1.00/1.075) |
| pb_hips_width | pb | unit_interval | 0..1 | 0.5676111280918122 | PARAMETRIC-BODY §1.1 (30.0/34.9/40.0 cm); neutral is the spec-of-record value |
| pb_mons | pb | unit_interval | 0..1 | 0.25 | PARAMETRIC-BODY §1.16 (−0.5/0/…) |
| pb_nipple_diameter | pb | unit_interval | 0..1 | 0.4 | PARAMETRIC-BODY §1.13 (0.6/1.0/1.6 cm) |
| pb_nipple_projection | pb | unit_interval | 0..1 | 0.3 | PARAMETRIC-BODY §1.14 (0.2/0.5/1.2 cm) |
| pb_softness_belly | pb | unit_interval | 0..1 | 0.5 | PARAMETRIC-BODY §3.1 (springs consume it; 0.5 = the R5 tuning point) |
| pb_softness_bust | pb | unit_interval | 0..1 | 0.5 | PARAMETRIC-BODY §3.1 |
| pb_softness_glutes | pb | unit_interval | 0..1 | 0.5 | PARAMETRIC-BODY §3.1 |
| pb_softness_thighs | pb | unit_interval | 0..1 | 0.5 | PARAMETRIC-BODY §3.1 |
| pb_thigh_girth | pb | unit_interval | 0..1 | 0.36117647058823527 | PARAMETRIC-BODY §1.5 (47.26/53.40/64.26 cm) |
| pb_underbust | pb | unit_interval | 0..1 | 0.5 | PARAMETRIC-BODY §1.10 (22.89/24.89/26.89 cm) |
| pb_waist_width | pb | unit_interval | 0..1 | 0.40239147345225 | PARAMETRIC-BODY §1.2 (17.0/20.62/26.0 cm) |
| moondeep.height | moondeep | scalar | — | — | moondeep-rig/1 spec, top level (metres) |
| moondeep.z_scale | moondeep | scalar | — | — | moondeep-rig/1 spec, top level |
| moondeep.radial_scale | moondeep | scalar | — | — | moondeep-rig/1 spec, top level |
| moondeep.head_cap_z | moondeep | scalar | — | — | moondeep-rig/1 spec, top level |
| moondeep.pelvis_cap_z | moondeep | scalar | — | — | moondeep-rig/1 spec, top level |
| moondeep.bust.amp | moondeep | scalar | — | — | moondeep-rig/1 spec, bust |
| moondeep.bust.sigma | moondeep | scalar | — | — | moondeep-rig/1 spec, bust |
| moondeep.bust.z | moondeep | scalar | — | — | moondeep-rig/1 spec, bust |
| moondeep.bust_param.amp_canon | moondeep | scalar | — | 0.028 | moondeep-rig/1 spec, bust_param (canonical amplitude, identical in both subject specs) |
| moondeep.bust_param.m_min | moondeep | scalar | — | — | moondeep-rig/1 spec, bust_param (multiplier bound) |
| moondeep.bust_param.m_max | moondeep | scalar | — | — | moondeep-rig/1 spec, bust_param (multiplier bound) |
| moondeep.face.brow_z | moondeep | scalar | — | — | moondeep-rig/1 spec, face landmarks |
| moondeep.face.eye_x | moondeep | scalar | — | — | moondeep-rig/1 spec, face landmarks |
| moondeep.face.eye_z | moondeep | scalar | — | — | moondeep-rig/1 spec, face landmarks |
| moondeep.face.eyeball_centre_y | moondeep | scalar | — | — | moondeep-rig/1 spec, face landmarks |
| moondeep.face.eyeball_r | moondeep | scalar | — | — | moondeep-rig/1 spec, face landmarks |
| moondeep.face.iris_r | moondeep | scalar | — | — | moondeep-rig/1 spec, face landmarks |
| moondeep.face.mouth_z | moondeep | scalar | — | — | moondeep-rig/1 spec, face landmarks |
| moondeep.face.pupil_r | moondeep | scalar | — | — | moondeep-rig/1 spec, face landmarks |
| moondeep.hand.palm_length | moondeep | scalar | — | — | moondeep-rig/1 spec, hand |
| moondeep.hand.palm_half_width | moondeep | scalar | — | — | moondeep-rig/1 spec, hand |
| moondeep.hand.palm_half_thick | moondeep | scalar | — | — | moondeep-rig/1 spec, hand |
| moondeep.hand.flare | moondeep | scalar | — | — | moondeep-rig/1 spec, hand |
| moondeep.hand.joint_curl_deg | moondeep | vector | — | — | moondeep-rig/1 spec, hand (per-joint curl pair, degrees) |
| moondeep.hand.fingers.index.lengths | moondeep | vector | — | — | moondeep-rig/1 spec, hand.fingers (MAP C1 segment lengths) |
| moondeep.hand.fingers.index.radius | moondeep | scalar | — | — | moondeep-rig/1 spec, hand.fingers (MAP C1 widths) |
| moondeep.hand.fingers.middle.lengths | moondeep | vector | — | — | moondeep-rig/1 spec, hand.fingers (MAP C1) |
| moondeep.hand.fingers.middle.radius | moondeep | scalar | — | — | moondeep-rig/1 spec, hand.fingers (MAP C1) |
| moondeep.hand.fingers.ring.lengths | moondeep | vector | — | — | moondeep-rig/1 spec, hand.fingers (MAP C1) |
| moondeep.hand.fingers.ring.radius | moondeep | scalar | — | — | moondeep-rig/1 spec, hand.fingers (MAP C1) |
| moondeep.hand.fingers.pinky.lengths | moondeep | vector | — | — | moondeep-rig/1 spec, hand.fingers (MAP C1) |
| moondeep.hand.fingers.pinky.radius | moondeep | scalar | — | — | moondeep-rig/1 spec, hand.fingers (MAP C1) |
| moondeep.hand.fingers.thumb.lengths | moondeep | vector | — | — | moondeep-rig/1 spec, hand.fingers (MAP C1) |
| moondeep.hand.fingers.thumb.radius | moondeep | scalar | — | — | moondeep-rig/1 spec, hand.fingers (MAP C1) |
| moondeep.arm.shoulder | moondeep | vector | — | — | moondeep-rig/1 spec, arm stations |
| moondeep.arm.elbow | moondeep | vector | — | — | moondeep-rig/1 spec, arm stations |
| moondeep.arm.wrist | moondeep | vector | — | — | moondeep-rig/1 spec, arm stations |
| moondeep.arm.radii | moondeep | curve | — | — | moondeep-rig/1 spec, arm radii table |
| moondeep.leg.hip_x | moondeep | scalar | — | — | moondeep-rig/1 spec, leg |
| moondeep.leg.shoe_below_z | moondeep | scalar | — | — | moondeep-rig/1 spec, leg |
| moondeep.leg.sections | moondeep | curve | — | — | moondeep-rig/1 spec, leg section table |
| moondeep.torso_sections | moondeep | curve | — | — | moondeep-rig/1 spec, torso section table (MAP A5 station profiles) |
| moondeep.pelvis_sections | moondeep | curve | — | — | moondeep-rig/1 spec, pelvis section table (MAP A5) |
| moondeep.head_sections | moondeep | curve | — | — | moondeep-rig/1 spec, head section table (MAP A5) |
| neckFit.length_mm | neckfit | scalar | — | — | ADAPTATION-MAP A4 (neckFit length, mm) |
| neckFit.width_pct | neckfit | scalar | — | — | ADAPTATION-MAP A4 (neckFit width, %) |
| Bust_Proportion | lana_dials | unit_interval | 0..1 | 0 | Lana subject record (dial candidate; 0 = admitted proportions) |
| Hip_Proportion | lana_dials | unit_interval | 0..1 | 0 | Lana subject record (dial candidate; 0 = admitted proportions) |

## Seed couplings

Coupled-constraint guards over the seed parameters, named as
census data (the factory evaluates them; the gate carries them
and refuses a coupling outside this list).

| name | parameters | rule |
|---|---|---|
| socket_protection | shoulders, chest, fullness, muscle, upperArms | Clavicle compression is eased against rib-cage breadth so the shoulder socket cannot enter the rib cage (humanoit parameters.js, p[141]) |
| foot_counter_translation | footLength, legLength | The foot-length channel is counter-translated so the metatarsals advance without lifting the heel (parameters.js, p[152..153]) |
| arm_room_abduction | frame, fullness, muscle, shoulders, chest, waist, upperArms | Arm-room abduction is computed from proportion parameters in the pose layer; bone lengths stay fixed when posing (parameters.js, room term) |
| thigh_separation | fullness, muscle, hips, thighs | Moderate leg abduction on larger bodies keeps the thigh surface separate; computed in the pose layer (parameters.js, closing term) |
| pelvis_hub_composition | pb_hips_width, pb_waist_width, pb_glutes_size, pb_glutes_projection, pb_thigh_girth, pb_belly, pb_mons | Pelvis-hub composition law (PARAMETRIC-BODY §1.17): fields sum against the default base (C1), partition of unity on shared radial components (C2), the weld seam never separates (S1), leg-seam vertices take the leg field (S2) |
| bust_hub_anchoring | pb_bust_size, pb_bust_sag, pb_bust_spread, pb_bust_firmness, pb_underbust, pb_nipple_diameter, pb_nipple_projection, pb_areola_diameter | Bust-hub anchoring (§1.17 C3): the mound fields are anchored to the underbust crease and ride the underbust field's displacement; the nipple/areola seats ride the composed mound surface |

## Not seeded in v1 (named, with the reason)

- humanoit Creator `contour.*` station-level names and
  `proportion.*` names beyond the Momentum set: the sources of
  record name the families and their scale (161 authored contour
  values in the Anime starter), not an enumerable per-station
  list; the MoonDeep section tables above are the seeded
  station-table form. Seeding the Creator names is a follow-on
  act when a subject's census first enumerates them by name.
- humanoit `digits.*` beyond the MoonDeep spec surface and
  `smoothing.*` regional values: named as families in the
  ADAPTATION-MAP (C1/C2, D1), not enumerated per control in a
  source of record.
- MoonDeep spec fields that belong to other census classes —
  `hair_style` (hair), the garment blocks, `palette`, the
  `morphs` list (morphs_blendshapes), finger `base`/`dir`
  placement (skeleton_rig / mesh_geometry) — are not anatomy
  parameters and are not seeded here.
- Prima's labia: missing by design finding (PARAMETRIC-BODY
  §0.3.2, deferred authored geometry) — there is no parameter
  to seed.
