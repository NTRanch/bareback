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
  2026-12-20). Which hand-off *kinds* are admissible for a
  subclass is a pending ruling (loop record, DECISION NEEDED 1);
  until it lands, presence is enforced and kind is not.
- Generic-bucket prefixes (`code`, `data`, `assets`,
  `runtime_semantics`) stay generic: no hand-off is demanded.

## Seeded engine families

Availability as of loop iteration 1 (2026-12-20), re-derived from
the gap register's probe of the deployed fathom 0.9.12 card.

| Family | Example subclasses | Rung availability |
|---|---|---|
| `unity` | `unity.il2cpp`, `unity.shader_graph`, `unity.addressables` | Core census rungs deployed; `census_animator_graph_packed`, `produce_il2cpp_index` branch-only (BB-S1) |
| `pgmmv` | `pgmmv.enc` | `decrypt_pgmmv_enc` branch-only (BB-S1); census rung deployed |
| `rpgmaker` | `rpgmaker.data`, `rpgmaker.rpyc` | `census_rpgmaker_data` branch-only (BB-S1); rpyc decompiler carries the BB-S4 Py2-construct refusal class |
| `gamemaker` | `gamemaker.yyc` | `census_gamemaker_yyc` branch-only (BB-S1) |
| `wolf` | `wolf.project` | `census_wolf_project` branch-only (BB-S1) |
| `swf` | `swf.census` | `census_swf` branch-only (BB-S1) |
| `unreal` | `unreal.pak` | `write_unreal_pak` branch-only (BB-S1); census rungs deployed |
| `cri` | `cri.cpk`, `cri.acb` | `census_cpk` branch-only (BB-S1); ACB/USM deployed |
| `archive` | `archive.sevenz`, `archive.inmin` | `census_sevenz_archive`, `census_inmin_archive`, `extract_inmin_archive` branch-only (BB-S1) |
| `blender` | `blend.model` | `census_blend_model` branch-only (BB-S1) |
| `media` | `media.mp4_header` | `census_mp4_header` branch-only (BB-S1) |

## Pending sibling inputs

- **Agnietta animation model** (pixel-art programme, in flight):
  a third animation model — keyframes + transform interpolation
  (~21% of frames, durations 1/60 s–8 s) — not yet represented.
  The programme will publish a HARNESS INPUTS section; the loop
  absorbs it next iteration. Representation is DECISION NEEDED 2
  in the loop record (recommendation: `animation_model.<family>`
  Custom subclasses, not a new mandatory class).
- **Shader rungs** (shader capability programme, in flight):
  shader disassembly/RE rungs will join fathom's surface; until
  they land, shaders fold into `assets` / `code` with no named
  identity (the Maji §1.11 shape). Representation is DECISION
  NEEDED 3 (recommendation: a `shaders.<engine>` subclass family
  here, mandatory class only on evidence of escape).
