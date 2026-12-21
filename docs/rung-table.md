# Rung table — census subclasses and rung availability

Versioned data for `bareback-core`'s census algebra (DESIGN §11).
Engine-family subclasses ride the census as `ArtefactClass::Custom`
names under the convention below; this file is where the convention
and the families' availability state live. Availability is stated
against the *deployed* fathom card, never against branches — the
BB-S1 lesson (built ≠ available).

## Subclass naming convention

- A subclass name is `<family>.<aspect>`, lowercase snake_case
  segments joined by dots (e.g. `unity.shader_graph`).
- A name equal to, or prefixed by, a named sex-content census class
  (`<name>.` or `<name>_`) inherits that class's hand-off
  discipline: it counts as sex content and cannot reconcile
  without a named hand-off (`bareback-core`, loop iteration 1,
  2026-12-20). As of loop iteration 2 (Pax ruling 2026-12-20),
  the subclass also inherits the parent's admissible hand-off
  *kinds*: `HandoffTarget::fits` resolves the taxonomy parent
  (longest matching parent name) and judges the subclass by the
  parent's kinds. Presence alone no longer passes.
- Generic-bucket prefixes (`code`, `data`, `assets`,
  `runtime_semantics`) stay generic: no hand-off is demanded.
- Representation families seeded by ruling (`animation_model`,
  `shaders` — below) are not taxonomy-derived: no hand-off is
  demanded of them and no kind discipline is invented for them.

## Seeded engine families

Availability as of loop iteration 2 (2026-12-20), re-derived from
the deployed fathom 0.9.12 card (324 tools) and fathom main
`da84dcf` (328 tools).

| Family | Example subclasses | Rung availability |
|---|---|---|
| `unity` | `unity.il2cpp`, `unity.shader_graph`, `unity.addressables` | Core census rungs deployed; `census_animator_graph_packed`, `produce_il2cpp_index` branch-only (BB-S1) |
| `pgmmv` | `pgmmv.enc` | `decrypt_pgmmv_enc` branch-only (BB-S1); census rung deployed |
| `rpgmaker` | `rpgmaker.data`, `rpgmaker.rpyc` | `census_rpgmaker_data` branch-only (BB-S1); rpyc decompiler carries the BB-S4 Py2-construct refusal class |
| `gamemaker` | `gamemaker.yyc` | `census_gamemaker_yyc` branch-only (BB-S1). Timing evidence: in SoulQuest, playback rate is stored per sprite in the SPRT header (f32 speed at +68, speed type at +72: 0 = frames/sec, 1 = frames per game frame); SEQN carries no timing in that title — an animations census reads timing from the sprite artefacts, not from sequences |
| `wolf` | `wolf.project` | `census_wolf_project` branch-only (BB-S1) |
| `swf` | `swf.census` | `census_swf` branch-only (BB-S1) |
| `unreal` | `unreal.pak` | `write_unreal_pak` branch-only (BB-S1); census rungs deployed |
| `cri` | `cri.cpk`, `cri.acb` | `census_cpk` branch-only (BB-S1); ACB/USM deployed |
| `archive` | `archive.sevenz`, `archive.inmin` | `census_sevenz_archive`, `census_inmin_archive`, `extract_inmin_archive` branch-only (BB-S1) |
| `blender` | `blend.model` | `census_blend_model` branch-only (BB-S1) |
| `media` | `media.mp4_header` | `census_mp4_header` branch-only (BB-S1) |

## Representation families (seeded loop iteration 2, by Pax ruling)

### `animation_model.<family>` — how a title's animation is modelled

Not a mandatory class (ruling 2): a census declares the model
subclass alongside the animation classes it describes. Evidence
is the pixel-art programme's Stage 1 characterisations
(2026-12-20).

| Subclass | Model | Evidence |
|---|---|---|
| `animation_model.pgmmv_keyframe_interp` | Keyframes + transform interpolation: sparse keyframes carry per-keyframe durations (1/300 s units, spanning 1/60 s steps to 8 s); interpolated frames are generated between keyframes, linearly, over offset / scale / rotation / alpha / tint — no easing, no speed curve | Agnietta (PGMMV): 313 animations, 2,676 motions, 3,563 directions, 10,947 frames; interpolation types 1+2 on 2,994 frames (27.3%). Non-visual timeline tracks (wall / collision / attack / connection) ride alongside each direction |
| `animation_model.gamemaker_sprite_frames` | Frame-list playback: a sprite is an ordered frame list; the playback rate is per-sprite header data (see the `gamemaker` row), not a shared timeline | SoulQuest (GameMaker): 2,218 SPRT entries censused; timing extracted per sprite by the programme's `sq_timing.py` |

### `shaders.<engine>` — shader artefacts with a named identity

Seeded by ruling 3 so shaders stop folding anonymously into
`assets` / `code` (the Maji §1.11 shape). Not a mandatory class;
it becomes one only on evidence of shader artefacts escaping
reconciliation.

| Subclass | State |
|---|---|
| `shaders.unity` | Four rungs landed on fathom main `da84dcf` (328 tools): `census_unity_shaders`, `extract_unity_shaders`, `resolve_unity_shaders` (wrapped-tail resolution + decompile), `disassemble_shader_bytecode` (standalone DXBC / SPIR-V). Deployed card is still 0.9.12 / 324 — availability is main-only until the deploy round runs |
| `shaders.gamemaker` | The SHDR chunk carries BOTH original source text (per target) and compiled DXBC — the only corpus class where shader source survives shipping (SoulQuest: 53 shaders). The missing rung is only the SHDR walker/carver in fathom's gamemaker surface; commissioned, not landed — census-level only today |
| `shaders.godot` | `.gdshader` is source text inside the PCK; covered by PCK extraction + the GLSL-family skills. No bytecode rung needed |
| `shaders.pixijs` | GLSL as JS string literals, engine-stock only; supporting class, no dedicated rung |

Engine-side note: clip-format WGSL validation now runs at parity
in both engines — torogao-format's Naga gate and lumen's, landed
in lumen's own tree (lumen `9949381`, 2026-12-20). That is a
hand-off surface fact for clip shaders, not a fathom rung.

## Sibling inputs absorbed (loop iteration 2)

- **Pixel-art programme HARNESS INPUTS** (full loop, 2026-12-20):
  the Agnietta keyframe-interpolation model (absorbed above as
  `animation_model.pgmmv_keyframe_interp`; the iteration-1
  "~21% of frames" estimate is superseded by the Stage 1 census:
  27.3% interpolated), SoulQuest per-sprite timing storage
  (absorbed in the `gamemaker` row + the frame-list model), the
  Tier S scene-class distributions, and the SK-0665–0669
  amendments. The programme's flag — no change alters the 21
  census classes, stage gates, manifests, or pins — was verified
  against this loop's own grill, not trusted: the mandatory set
  in code is still 21 and the Agnietta model enters as a
  subclass, not a class; the programme's decisions amend the
  keeper spec and SK-0667's gates (shameless domain), not
  bareback's spine; bareback-mcp carries no manifest naming the
  changed surfaces; and no bareback pin references SK-0665–0669
  or their digests (the only skill ID named in the tree is
  SK-0642, in the agents crate's docs, unamended). The
  scene-class distributions calibrate keeper gates M1/M3 in the
  shameless programme; they name no artefact class of an
  original under RE census, so bareback takes no change from
  them.
- **Shader capability programme** (2026-12-20): the four rungs
  above, landed on fathom main `da84dcf`; skills SK-0685 /
  SK-0686 registered (registry 685 — see BB-S5's cure).
