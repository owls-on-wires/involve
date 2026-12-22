# Changelog

Involve's releases, newest first. Each section lists what a user sees
change in that release: what is new, what changed, what was fixed and the
known limits. CI publishes each section as that release's notes on GitHub.
The full design record of each release (the derivations, the measurements
and the decisions) is in the repository's history at that release's tag:
`git show involve-v1.26.0:CHANGELOG.md` gives the record as it was written
for 1.26.0 and every release before it.

A comment in the code cites the rung that introduced its line (`rung
AM.3`, `S.2`). A rung's letter names its batch, and the full record of a
release up to 1.26.0 is at its tag; the table gives each batch's release:

| Rungs | Batch | Release |
|---|---|---|
| T.1, T.2, 5.2, ... | the Python engine | - |
| R | phase R, the port to Rust | 0.2.0 |
| V | v1 | 1.0.0 |
| N | v1.1, the viewer batch | 1.1.0 |
| M | v1.2, the viewer as a workbench | 1.2.0 |
| D | v1.3, the documentation | 1.2.1 |
| S | v1.4, the solver's standing faults | 1.3.0 |
| P | v1.5, the patch after the solver batch | 1.3.1 |
| C | the clean-up before the ladders (cited as `goal-v1.4.0`) | 1.4.0 |
| A | the public repository standing alone | 1.4.1 |
| B | the run file, the cable and the camera | 1.5.0 |
| E | the spring | 1.6.0 |
| F | springs in the viewer | 1.7.0 |
| G | a cascade's handover to friction (issue 0001) | 1.7.1 |
| H | the handover's crawl (issue 0001) | 1.7.2 |
| L | what is seen is what is picked | 1.8.0 |
| J | the twisted segment | 1.9.0 |
| K | the runner | 1.10.0 |
| Q | the mechanisms a maker prints | 1.11.0 |
| U | the coupling | 1.12.0 |
| W | the closed loop | 1.13.0 |
| X | the screw and the joint spring | 1.14.0 |
| Y | contact | 1.15.0 |
| Z | laws between joints | 1.16.0 |
| AA | joint reactions | 1.17.0 |
| AB | the belt | 1.18.0 |
| AC | joints of more than one coordinate | 1.19.0 |
| AD | force laws | 1.20.0 |
| AE | a strike held, a plot whole, the weekly run | 1.21.0 |
| AF | the outputs held to hand predictions | 1.21.1 |
| AG | one file out of every run | 1.22.0 |
| AH | the parts drawn | 1.23.0 |
| AJ | fixes after the viewer batch | 1.23.1 |
| AI | a run that finishes, and says what it gave up | 1.24.0 |
| AK | guides from the mesh | 1.25.0 |
| AL | what a scene costs, measured and bounded | 1.26.0 |
| AM | the makers' fourth round | 1.27.0 |
| AN | the format without its history (cited as 2.0.0's items) | 2.0.0 |

## 2.0.0 - the format without its history (tag `involve-v2.0.0`, 2026-12-22)

The feedback from the first hundred mechanisms another agent built against
Involve, read against the pages, said where the product broke from the
owner's picture: a format that carried the retired particle solver's mode
and fields and a `tendons` section that held the gears, a cord every scene
had to carry for no reason, a viewer that drew by rule where the scene had
the real geometry, a design check blind to two parts drawn through each
other, and pages that taught a scene that runs rather than one that looks
like the parts. This release answers all four, and with them the
repository's folders and the release's download.

It breaks every scene written for 1.27.0: the scene format is now the
format 2.0 (`involve_scene` 19), the input commands refuse every earlier
version by name, and `involve migrate scene.json` rewrites a scene of any
earlier version into it (`docs/migrating.md`). Ground rule 2 was suspended
for this release by the owner's decision (2026-12-19); every other rule
holds. A release is now one archive per platform with the docs and the
examples inside (`docs/install.md`).

### The format 2.0: what was removed, what was renamed, and `involve migrate`

**What was removed.** The retired particle solver's mode and fields, which
1.27.0 kept as read and nothing ran (`docs/migrating.md`, "What it drops", is
generated from `involve migrate`'s own tables):

- `solver.mode`: there is one solver, the one the mode `"tendon"` named.
- Every particle field of `solver`: `spacing`, `substep`, `iterations`,
  `contact_margin`, `penetration_target`, `slack_tension`, `damping`,
  `damping_until`, `theta`, `beta_damping`, `release_margin`,
  `friction_iterations`, `lay_forces`, `crease`, `wrap`, `lay_settle` and
  `adaptive`. What `solver` holds now is the step's own: `step`,
  `newton_tol`, `newton_max`, `route_check`, `route_interval` and
  `strict`, today's `tendons.settings` merged into it.
- The top-level `cables[]`, the particle solver's cords.
- A body's particle fields: `density`, `samples`, `grooves`,
  `sample_subset`, `sample_margin`, `play`, `joint_point`, `tilt` and
  `wrap`.
- The cord a scene had to carry (rung AN.4). `cords` may be empty or
  absent when the scene has any other element, or only bodies and drives:
  a driven arm with nothing attached is a scene. `tendon.npz` with no cord
  writes its cord tables empty, `summary.md` says "no cords", the start
  checks and the design check skip the cord rows, and the viewer's cord
  panels show nothing. The ladder cases `cordless_driven_arm` and
  `cordless_spring_pendulum`, red on 1.27.0 (which refuses a scene with no
  cord) and green now, and a fuzz seed with no cord hold it. A scene of
  bodies alone is still refused, by the input commands: nothing to run.

**What was renamed.** The `tendons` wrapper is gone, and the word "tendon"
left the format and the pages (`tendon.npz` keeps its name: readers of a
run are not broken). Each list is a top-level section named for what it
holds; `loads`, `stops` and `contacts` rose beside them (decision 12), and
`scenario` keeps the run's world:

| Through version 18 | In the format 2.0 |
|---|---|
| `tendons.cables` | `cords` |
| `tendons.joints`, `springs`, `couplings`, `pins`, `slots`, `laws`, `forces` | `joints`, `springs`, `couplings`, `pins`, `slots`, `laws`, `forces` |
| `tendons.settings` | `solver` |
| `scenario.loads`, `scenario.stops`, `scenario.contacts` | `loads`, `stops`, `contacts` |
| `scenario` | `scenario`: `gravity`, `duration`, `output_rate`, `expect`, `taut` |

Every other field keeps its name and its meaning. `docs/scene-format.md`,
`docs/scene.schema.json` (what `involve schema` prints) and
`docs/limits.md` are regenerated from the code for the new format
(rung AN.7); the VS Code client (`clients/vscode/`) validates against the
new schema. The scene generators under `tests/design/` and `tests/cases/`
write version 19, so each committed scene is what its script writes.

**`involve migrate SCENE|CONTAINER [-o OUT]`** (rung AN.5) reads a scene of
any version from 1 to 19 and writes it in the new form, deterministically:
in place, or to `OUT`; in an `.iscene` or an `.isim` the scene member is
rewritten and every other member kept byte for byte. It prints what it
dropped (the particle fields; a stay, a cord whose every node is on a body
fixed to the world, which pulls nothing; and an `Anchor`-style body, fixed
to the world with no mesh, shape, guides or mass, that only such a stay
named), what it moved, and any old `solver` value that differed from the
`tendons.settings` value the run read. It refuses by name a moving body
with a mesh and a `density` and no `mass` (the old run refused it, and
dropping the density would make it weigh nothing). The writer
(`Scene::to_json`) writes only version 19. Today's reader stays whole as
`involve_scene::legacy` (decision 9), used by `involve migrate` and by the
readers of a run's scene. A fuzz target `migrate` has a seed of each old
version, proving the refusal and the migration.

**The one rewrite** (rung AN.6). Every scene in the repository was rewritten by `involve migrate` (rung
AN.5's command), and from then on the input commands refuse the earlier
versions. The rewrite is one commit, `involve: rung AN.6 - every scene of
the repository rewritten by involve migrate as version 19`, and a second
pass of the same command for the design check's twelve display fixtures,
whose files are named `scene.display` and which the first pass's list of
`.json` files missed.

- **The input commands refuse versions 1 to 18 by name.** `involve run`,
  `check` and `pack` (a loose scene, a folder or a container; `pack
  --no-check` too) read the scene through `Scene::load_input`,
  `Scene::parse_input` or `Container::input_scene`, which refuse a
  document of an earlier version at `involve_scene` before anything else
  is read or written, with the one remedy (exit 65):

  ```
  involve run: scene.json: involve_scene: expected the scene format's version 19 (versions 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18 are an earlier format, which `involve migrate` rewrites); found 11; adjust: run `involve migrate scene.json`, which rewrites the scene as version 19 and says what it dropped and moved, then give the command the migrated scene
  ```

  `crates/involve/tests/fail_well.rs`'s
  `a_scene_of_an_earlier_version_is_refused_naming_involve_migrate` holds
  every word above for `run`, `check`, `pack` and a packed `.iscene`, and
  that the migrated scene runs.
- **A run's scene is read through the old reader** (decision 9): the
  viewer, an `.isim`, the scene oracle and the tests over `reference/`
  read any version (`Scene::load`, `Scene::parse`, `Container::scene`),
  an old one through `involve_scene::legacy` with nothing dropped, so an
  old run's stay keeps its column. The viewer answers a version-19 scene
  from its old written form (`Scene::legacy_doc`), so a migrated scene's
  responses are its old scene's, the dropped stay aside (ground rule 4);
  the scene crate's `a_version_19_scenes_old_form_is_the_same_scene` holds
  that form to the scene for every repository scene. The 150 frozen
  viewer responses and the scene oracle pass unchanged. A test over
  `reference/` that runs the binary gives it the scene's in-memory
  migration (`crates/involve/tests/common/mod.rs`'s `current`: the old
  reader's scene written by `Scene::to_json`, nothing dropped but the
  particle solver's fields, the meshes named by their absolute paths, in
  the test's scratch folder); nothing under `reference/` is written.
- **Kept in the old format on purpose:** `reference/` (decision 9);
  `tests/fixtures/format/every_field.json` (the migration's own fixture,
  every field of the old format, read by `crates/scene/tests/migrate.rs`); the scene crate's `scene_v1_*`,
  `scene_v2_*`, `scene_v3_tendons_null*`, `scene_unicode*` and
  `scene_v_true*` fixtures and their `.written.json` twins (they test the
  old reader the run readers use); `fuzz/corpus/migrate` (a seed of each
  old version, proving the refusal and the migration); and the old seeds of
  `fuzz/corpus/scene_json`, beside which the corpus gains 223 version-19
  seeds (each old seed `involve migrate` takes, migrated) and the 123
  version-19 inputs the scene crate's tests pin.
  `fuzz/scenes/every_display` is the scene crate's every-display-field
  scene as `Scene::to_json` writes it (version 19, its stay kept, since
  its display fields are on it). The scene generators under
  `tests/design/` and `tests/cases/winch_stall/make_meshes.py` were ported
  to write version 19 after the rewrite (rung AN.7).

- **What the rewrite makes visible.** Version 19's reader (rung AN.5)
  holds a scene's top level to the format's fields, so a misspelt
  top-level field (`desgin_check`) is now refused by name with the field
  meant as its remedy (exit 65: "adjust: rename `desgin_check` to
  `design_check`, or remove it"), where through 1.27.0 check and run noted
  it and ran the scene as written (M.6); `design.rs`'s
  `a_near_miss_at_the_top_is_refused_naming_the_field_meant` holds it, and
  `docs/scene-format.md` says so. A
  field the program keeps unread must now be one the format has
  (`files.rs`' record test keeps a `scenario.expect` entry where it kept an
  unknown top-level field). The dropped stays had also hidden two gaps in
  the ladder's energy walk: each slack stay added about 8.9e-14 J of
  rounding to the floor, under which `contact_drag_held` and
  `screw_contact_heavy` passed; with the stays gone, `held_creep` gives a
  held contact against a driven body or a screw the creep allowance its
  generalised mass sets (measured with the stays put back: the energy,
  `q` and `v` arrays bit-identical at h and h/2, so the runs did not
  change, the bound did).

The rewritten scenes (349 files: the first pass's 338 less
`tests/fixtures/format/every_field.json`, which was put back, and the
second pass's 12), each by `target/release/involve migrate FILE`:

- `docs/examples/` (23): `1-hang`, `10-spring`, `11-twisted-string`, `12-sheath`, `13-sheath-core`, `14-gearbox`, `15-linkage`, `16-lead-screw`, `17-latch`, `18-cam`, `19-arm`, `2-incline`, `20-belt`, `21-gimbal`, `22-lid`, `23-shapes`, `3-capstan`, `4-lever`, `5-drum`, `6-arm`, `7-design-check`, `8-mesh`, `9-counterweight`
- `tests/cases/` (115): `belt_hold_slip`, `belt_ratio`, `belt_slip`, `belt_tensioner`, `bumper_settle`, `cam_lift`, `cam_liftoff`, `capstan_short_span`, `capstan_slip`, `chain_catch`, `chain_pendulum`, `chain_reactions`, `conical_pendulum`, `contact_border_drop`, `contact_coplanar_four`, `contact_coplanar_frames`, `contact_coplanar_handover`, `contact_coplanar_mixed_mu`, `contact_coplanar_twist`, `contact_detent`, `contact_dog_catch`, `contact_drag_held`, `contact_driven_slip`, `contact_handover_hinged`, `contact_journal`, `contact_latch`, `contact_latch_trip`, `contact_lever_drag`, `contact_lever_hold`, `contact_pin_slot`, `contact_snap`, `contact_touch_no_load`, `cordless_driven_arm`, `cordless_spring_pendulum`, `counterweight_lid`, `coupling_arm`, `coupling_backdrive`, `coupling_backlash`, `coupling_brake_rest`, `coupling_catch_loss`, `coupling_hoist`, `coupling_idle_band`, `coupling_lossy_drag_reversal`, `coupling_rack`, `coupling_train`, `coupling_worm`, `crank_slider`, `damped_catch`, `damped_hang`, `damper_terminal`, `dead_point_rub`, `determined_pair_at_bound`, `determined_rest_fine_step`, `drawer_slide`, `drive_drag`, `dropped_part`, `escapement_catch`, `escapement_strike`, `fourbar`, `fourbar_drag`, `free_drop`, `friction_handover`, `friction_tackle`, `gimbal`, `gimbal_angles`, `handover_corner`, `hinge_lever`, `law_fine_step`, `law_gear_steady`, `law_open_reach_halved`, `law_pawl_recatch`, `law_pin_lay`, `law_seated_drift`, `law_wedge`, `law_wedge_lock`, `law_wedge_smooth`, `living_hinge`, `loaded_wrap`, `magnet_latch`, `parallelogram`, `pendulum_drag`, `pin_friction`, `post_wrap`, `ratchet_clicks`, `ratchet_clicks_mu`, `ratchet_clicks_tenth`, `ratchet_hold`, `scissor_lift`, `screw_contact_heavy`, `screw_lift`, `screw_lock`, `sleeve_bunch`, `sleeve_friction`, `sleeve_strings`, `slide_pressed`, `soft_cup`, `soft_jam`, `spring_cord`, `spring_preload`, `spring_ring`, `spring_slip`, `spring_stop`, `spun_shaft`, `static_incline`, `tackle`, `thread_pushed`, `toggle_clamp`, `torsion_lid`, `torsion_swing`, `twist_actuator`, `twist_statics`, `twist_stroke`, `twist_swing`, `winch_stall`, `world_reactions`
- `tests/design/` (120): `belt/frictionless`, `belt/near`, `belt/past`, `belt/slack`, `belt/slipping`, `belt/toothed`, `belt/within`, `bend_radius/at_declared`, `bend_radius/at_default`, `bend_radius/below_declared`, `bend_radius/below_default`, `capstan/high`, `capstan/within`, `contact/beside`, `contact/coplanar_four`, `contact/coplanar_three`, `contact/dog_carried_away`, `contact/dog_carried_in`, `contact/dog_carried_short`, `contact/dog_laid_in`, `contact/friction_face_one`, `contact/friction_faces`, `contact/handover`, `contact/handover_tilted`, `contact/on_edge`, `contact/past`, `contact/seated`, `cord_clearance/acknowledged`, `cord_clearance/clear`, `cord_clearance/near`, `cord_clearance/touch`, `display/module_fit (scene.display)`, `display/module_off (scene.display)`, `display/pin_fit (scene.display)`, `display/pin_off (scene.display)`, `display/radii_fit (scene.display)`, `display/radii_off (scene.display)`, `display/screw_inside (scene.display)`, `display/screw_outside (scene.display)`, `display/shape_fit (scene.display)`, `display/shape_off (scene.display)`, `display/teeth_fit (scene.display)`, `display/teeth_off (scene.display)`, `drum_capacity/past_anchor`, `drum_capacity/to_anchor`, `force/bumper_compressed`, `force/bumper_touching`, `force/gate_on_rest`, `force/lid_holds`, `force/lid_weak`, `force/magnet_balance`, `force/magnet_holds`, `force/magnet_past_balance`, `force/magnet_rounded_holds`, `force/magnet_touching_holds`, `force/magnet_touching_weak`, `force/magnet_weak`, `free_body/floating`, `free_body/held`, `free_body/loose`, `free_body/motor_table`, `free_body/on_magnet`, `law/closed_beside`, `law/closed_beside_open`, `law/holding`, `law/holding_jam`, `law/holding_jam_mu0`, `law/jam`, `law/jam_clear`, `law/jam_down`, `law/liftoff`, `law/liftoff_under`, `law/overshoot`, `law/overshoot_linear`, `law/past`, `law/past_seated`, `pin/closed`, `pin/law/closed`, `pin/law/driven`, `pin/law/open`, `pin/load/past`, `pin/load/share`, `pin/load/under_share`, `pin/load/within`, `pin/open`, `plausible/dense`, `plausible/tungsten`, `singular/dead_friction`, `singular/dead_friction_mu0`, `singular/dead_friction_past`, `singular/near`, `singular/short`, `singular/toggle`, `spring/above_solid`, `spring/below_solid`, `spring/past`, `spring/wire_half`, `spring/wire_under_half`, `spring/within`, `stop/beside`, `stop/carried_past`, `stop/carried_seated`, `stop/overlapping`, `stop/past`, `stop/seated`, `twist/past`, `twist/taut`, `twist/within`, `units/gravity`, `units/gravity_near`, `via_angle/fold`, `via_angle/hairpin`, `via_angle/slight`, `via_angle/turning`, `wrap_angle/crossed`, `wrap_angle/enough`, `wrap_angle/inside`, `wrap_angle/outside`, `wrap_angle/small`, `wrap_angle/uncrossed`
- `tests/golden/` (59): `L5/cycle`, `L5/cycle_down`, `L5/cycle_h0.5ms`, `L5/cycle_horizontal`, `L5/cycles3`, `L5/cycles3_h0.5ms`, `L5/push`, `L5/push_lock_shim`, `L5/push_mu0`, `L5/stroke`, `L5/stroke_lock_shim`, `L5/sweep_mu0.05`, `L5/sweep_mu0.06`, `L5/sweep_mu0.07`, `L5/sweep_mu0.08`, `L5/sweep_mu0.09`, `L5/sweep_mu0.1`, `L5/sweep_mu0.11`, `L5/sweep_mu0.12`, `L5/sweep_mu0.13`, `L5/sweep_mu0.14`, `L5/sweep_mu0.15`, `T1/capstan_120_mu0.1_x0.99`, `T1/capstan_120_mu0.1_x1.01`, `T1/capstan_120_mu0.3_x0.99`, `T1/capstan_120_mu0.3_x1.01`, `T1/capstan_180_mu0.1_x0.99`, `T1/capstan_180_mu0.1_x1.01`, `T1/capstan_180_mu0.3_x0.99`, `T1/capstan_180_mu0.3_x1.01`, `T1/capstan_540_mu0.1_x0.99`, `T1/capstan_540_mu0.1_x1.01`, `T1/capstan_540_mu0.3_x0.99`, `T1/capstan_540_mu0.3_x1.01`, `T1/drum_p0mm`, `T1/drum_p1.2mm`, `T1/faults`, `T1/hang_down`, `T1/hang_oblique`, `T1/hang_sideways`, `T1/step_capstan_x0.5`, `T1/step_capstan_x2`, `T1/step_drum_x0.5`, `T1/step_drum_x2`, `T1/step_hang_x0.5`, `T1/step_hang_x2`, `T1/step_stop_x0.5`, `T1/step_stop_x2`, `T1/step_tackle_x0.5`, `T1/step_tackle_x2`, `T1/step_work_x0.5`, `T1/step_work_x2`, `T1/stop`, `T1/tackle_mu0`, `T1/tackle_mu0.2`, `T1/work`, `T2/r4_broken`, `T2/r4_stroke`, `budget_cord_chain`
- `tests/fixtures/` (2): `chain/moved_start.json`, `chain/two_link.json`
- `fuzz/scenes/` (1): `every_display`
- `ui/e2e/fixtures/` (13): `capstan.iscene`, `carriage.iscene`, `colour.json`, `counterweight.iscene`, `elbow.iscene`, `faults.iscene`, `issue-0002-minimal.iscene`, `relay.iscene`, `shapes.json`, `spring.json`, `tackle.iscene`, `turning.json`, `winch.iscene`
- `crates/` (16): `involve/tests/reactions/triage-0020-minimal-chained-slide.iscene`, `involve/tests/reactions/triage-0020-minimal.iscene`, `involve/tests/stall/worm_overhauled.json`, `scene/tests/fixtures/belt_scene.json`, `scene/tests/fixtures/forces_scene.json`, `scene/tests/fixtures/joints_scene.json`, `scene/tests/fixtures/loop_scene.json`, `scene/tests/fixtures/stop_scene.json`, `scene/tests/fixtures/twist_scene.json`, `scene/tests/fixtures/walk4_slide_mu.json`, `tendon/tests/laws/triage-0016-probe.json`, `tendon/tests/laws/triage-0017-minimal.json`, `tendon/tests/reach/triage-0018-minimal.json`, `tendon/tests/reach/triage-0018-scene.json`, `tendon/tests/reactions/triage-0020-minimal-chained-slide.json`, `tendon/tests/reactions/triage-0020-minimal.json`

The scenes quoted in Rust string literals were rewritten as version 19
by hand, section by section, every element kept (a stay and its anchor
too, so no index a test asserts moves): the tendon crate's 77, the
monitors, output, design and viewer crates' 24, and those the involve
crate's tests hand to the binary. Left in the old layout, each because
version 19 refuses or does not have what it holds: scenes of bodies alone
(`involve guides`' own scene for a shape, `crates/monitors/src/fit.rs`'s
for pasted guides, three shape-inertia tests in `crates/design`, one in
`crates/monitors/src/check.rs`), the particle solver's fields
(`refusal_form.rs`'s particle cap, `deflection.rs`, `path_safety.rs`,
`fit_ladder.rs`'s spacing), and the tests of the old reader and of the
migration themselves (`crates/scene/tests`, `level_t.rs`'s version-2
scene). The involve crate's `docs_model.rs` builds 33 of its scenes in
the old layout and writes each as version 19 (`Scene::to_json`) before the
binary reads it.

**The meaning kept.** `tools/migrate_meaning.sh` runs each scene a
rewrite commit changed twice, the text before it on 1.27.0's binary and
the text after on this one, in two trees with the same relative paths, and
compares the runs: byte-identical `tendon.npz`, `trajectory.npz` and
`events.csv` where nothing was dropped; where a stay was dropped, every
remaining array equal within the scene's `newton_tol` (entries matched by
the name the outputs' meta gives them), `events.csv` the same once the
stay's own rows are out, and the arrays the stay itself entered reconciled
to its own terms: `energy`'s `elastic` and `start` less its strain energy
(half the tension times the stretch, from the old run's `tension`,
`length` and `rest`), `reaction_force` on the bodies it ties less its pull
(its pulls summing to nothing, an end's pull its segment's tension), and
`reaction_moment` differing only on those bodies. A taut stay (the
contact cases' `tie`, 0.3 N of pretension between `Frame` and `Plate`) is
the only kind that moves an array beyond the motion's: 0.0035 J of strain
energy and 0.227 N of reaction on the two fixed bodies, both exactly its
own. Its print:

```
350 scenes: 350 kept their meaning (158 lost a stay; 38 refused or failed alike by both; 2 run only by 2.0.0, having no cord), 0 did not
```

The 38 are refused, or stopped, by both binaries in the same words (a
case of a refusal, a stall by design, a fixture whose meshes live
elsewhere); the 2 are AN.4's `cordless_*` cases, which 1.27.0 refuses for
having no cord. The 350 are the 349 above and `every_field.json` as the first pass
migrated it. The table, one row a scene:

<details><summary>tools/migrate_meaning.sh's table</summary>

| Scene | From version | Dropped | tendon.npz | trajectory.npz | events.csv | Meaning |
|---|---:|---|---|---|---|---|
| `crates/involve/tests/reactions/triage-0020-minimal-chained-slide.iscene` | 16 | stay `tie` | within newton_tol | within newton_tol | identical | kept |
| `crates/involve/tests/reactions/triage-0020-minimal.iscene` | 16 | stay `tie` | within newton_tol | within newton_tol | identical | kept |
| `crates/involve/tests/stall/worm_overhauled.json` | 16 | stay `stay`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | refused by both (exit 1), in the same words |
| `crates/scene/tests/fixtures/belt_scene.json` | 14 | nothing | identical | identical | identical | kept |
| `crates/scene/tests/fixtures/forces_scene.json` | 16 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | refused by both (exit 1), in the same words |
| `crates/scene/tests/fixtures/joints_scene.json` | 15 | nothing | identical | identical | identical | kept |
| `crates/scene/tests/fixtures/loop_scene.json` | 9 | stay `cord`, body `Frame` | - | - | - | refused by both (exit 65), in the same words |
| `crates/scene/tests/fixtures/stop_scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `crates/scene/tests/fixtures/twist_scene.json` | 6 | nothing | identical | identical | identical | kept |
| `crates/scene/tests/fixtures/walk4_slide_mu.json` | 3 | nothing | identical | identical | identical | kept |
| `crates/tendon/tests/laws/triage-0016-probe.json` | 16 | nothing | identical | identical | identical | kept |
| `crates/tendon/tests/laws/triage-0017-minimal.json` | 16 | stay `stay`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `crates/tendon/tests/reach/triage-0018-minimal.json` | 16 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `crates/tendon/tests/reach/triage-0018-scene.json` | 16 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `crates/tendon/tests/reactions/triage-0020-minimal-chained-slide.json` | 16 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `crates/tendon/tests/reactions/triage-0020-minimal.json` | 16 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `docs/examples/10-spring/scene.json` | 4 | nothing | identical | identical | identical | kept |
| `docs/examples/11-twisted-string/scene.json` | 6 | nothing | identical | identical | identical | kept |
| `docs/examples/12-sheath/scene.json` | 6 | nothing | identical | identical | identical | kept |
| `docs/examples/13-sheath-core/scene.json` | 7 | nothing | identical | identical | identical | kept |
| `docs/examples/14-gearbox/scene.json` | 8 | stay `stay`, body `Frame`, body `Bracket` | within newton_tol | within newton_tol | identical | kept |
| `docs/examples/15-linkage/scene.json` | 9 | stay `stay`, body `Frame`, body `Bracket` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `docs/examples/16-lead-screw/scene.json` | 10 | stay `stay`, body `Frame`, body `Bracket` | within newton_tol | within newton_tol | identical | kept |
| `docs/examples/17-latch/scene.json` | 11 | stay `stay`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `docs/examples/18-cam/scene.json` | 12 | stay `stay`, body `Bracket` | within newton_tol | within newton_tol | identical | kept |
| `docs/examples/19-arm/scene.json` | 13 | stay `stay`, body `Frame`, body `Post` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `docs/examples/1-hang/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `docs/examples/20-belt/scene.json` | 14 | nothing | identical | identical | identical | kept |
| `docs/examples/21-gimbal/scene.json` | 15 | nothing | identical | identical | identical | kept |
| `docs/examples/22-lid/scene.json` | 16 | stay `stay`, body `Box`, body `Bracket` | within newton_tol | within newton_tol | identical | kept |
| `docs/examples/23-shapes/scene.json` | 17 | nothing | identical | identical | identical | kept |
| `docs/examples/2-incline/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `docs/examples/3-capstan/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `docs/examples/4-lever/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `docs/examples/5-drum/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `docs/examples/6-arm/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `docs/examples/7-design-check/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `docs/examples/8-mesh/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `docs/examples/9-counterweight/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `fuzz/scenes/every_display/scene.json` | 17 | stay `sheath` | - | - | - | refused by both (exit 65), in the same words |
| `tests/cases/belt_hold_slip/scene.json` | 16 | nothing | identical | identical | identical | kept |
| `tests/cases/belt_ratio/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/belt_slip/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/belt_tensioner/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/bumper_settle/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/cam_liftoff/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/cam_lift/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/capstan_short_span/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/capstan_slip/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/chain_catch/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/chain_pendulum/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/chain_reactions/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/conical_pendulum/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/contact_border_drop/scene.json` | 16 | stay `tie`, body `Frame` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/contact_coplanar_four/scene.json` | 16 | stay `dummy`, body `Frame` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/contact_coplanar_frames/scene.json` | 16 | stay `dummy`, body `Frame` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/contact_coplanar_handover/scene.json` | 16 | stay `tie` | within newton_tol, energy, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/contact_coplanar_mixed_mu/scene.json` | 16 | stay `dummy`, body `Frame` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/contact_coplanar_twist/scene.json` | 16 | stay `dummy` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/contact_detent/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/contact_dog_catch/scene.json` | 16 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/contact_drag_held/scene.json` | 16 | stay `stay`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/contact_driven_slip/scene.json` | 17 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/contact_handover_hinged/scene.json` | 16 | stay `tie`, body `Post` | within newton_tol, energy, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/contact_journal/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/contact_latch/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/contact_latch_trip/scene.json` | 16 | nothing | identical | identical | identical | kept |
| `tests/cases/contact_lever_drag/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/contact_lever_hold/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/contact_pin_slot/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/contact_snap/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/contact_touch_no_load/scene.json` | 17 | stay `stay`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/cordless_driven_arm/scene.json` | 3 | nothing | - | - | - | 1.27.0 refuses a scene with no cord, which 2.0.0 runs (rung AN.4) |
| `tests/cases/cordless_spring_pendulum/scene.json` | 3 | nothing | - | - | - | 1.27.0 refuses a scene with no cord, which 2.0.0 runs (rung AN.4) |
| `tests/cases/counterweight_lid/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/coupling_arm/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/coupling_backdrive/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/coupling_backlash/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/coupling_brake_rest/scene.json` | 16 | stay `stay`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/coupling_catch_loss/scene.json` | 16 | stay `stay`, body `Frame`, body `Bracket` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/coupling_hoist/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/coupling_idle_band/scene.json` | 16 | stay `stay`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/coupling_lossy_drag_reversal/scene.json` | 16 | stay `stay`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | refused by both (exit 1), in the same words |
| `tests/cases/coupling_rack/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/coupling_train/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/coupling_worm/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/crank_slider/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/damped_catch/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/damped_hang/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/damper_terminal/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/dead_point_rub/scene.json` | 16 | stay `stay`, body `Frame` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/determined_pair_at_bound/scene.json` | 16 | stay `stay`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/determined_rest_fine_step/scene.json` | 17 | stay `stay`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/drawer_slide/scene.json` | 3 | stay `frame`, body `Post` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/drive_drag/scene.json` | 16 | stay `stay`, body `Frame`, body `Post` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/dropped_part/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/escapement_catch/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/escapement_strike/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/fourbar_drag/scene.json` | 16 | stay `stay`, body `Frame`, body `Post` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/fourbar/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/free_drop/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/friction_handover/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/friction_tackle/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/gimbal_angles/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/gimbal/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/handover_corner/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/hinge_lever/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/law_fine_step/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/law_gear_steady/scene.json` | 16 | nothing | identical | identical | identical | kept |
| `tests/cases/law_open_reach_halved/scene.json` | 17 | stay `tie`, body `Frame` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/law_pawl_recatch/scene.json` | 16 | nothing | identical | identical | identical | kept |
| `tests/cases/law_pin_lay/scene.json` | 16 | stay `stay`, body `Frame`, body `Post` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/law_seated_drift/scene.json` | 17 | stay `tie`, body `Frame` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/law_wedge_lock/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/law_wedge/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/law_wedge_smooth/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/living_hinge/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/loaded_wrap/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/magnet_latch/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/parallelogram/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/pendulum_drag/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/pin_friction/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/post_wrap/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/ratchet_clicks_mu/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/ratchet_clicks/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/ratchet_clicks_tenth/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/ratchet_hold/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/scissor_lift/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/screw_contact_heavy/scene.json` | 16 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/screw_lift/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/screw_lock/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/sleeve_bunch/scene.json` | 6 | nothing | identical | identical | identical | kept |
| `tests/cases/sleeve_friction/scene.json` | 6 | nothing | identical | identical | identical | kept |
| `tests/cases/sleeve_strings/scene.json` | 6 | nothing | identical | identical | identical | kept |
| `tests/cases/slide_pressed/scene.json` | 16 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/soft_cup/scene.json` | 16 | stay `tie`, body `Frame` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/soft_jam/scene.json` | 16 | stay `stay`, body `Frame`, body `Bracket` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/spring_cord/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/spring_preload/scene.json` | 3 | stay `frame`, body `Top`, body `Frame` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/spring_ring/scene.json` | 3 | stay `frame`, body `Post` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/spring_slip/scene.json` | 3 | stay `frame`, body `Post` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/spring_stop/scene.json` | 3 | stay `frame`, body `Top` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/spun_shaft/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/static_incline/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/tackle/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/thread_pushed/scene.json` | 16 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/toggle_clamp/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/cases/torsion_lid/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/torsion_swing/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/cases/twist_actuator/scene.json` | 6 | nothing | identical | identical | identical | kept |
| `tests/cases/twist_statics/scene.json` | 6 | nothing | identical | identical | identical | kept |
| `tests/cases/twist_stroke/scene.json` | 6 | nothing | identical | identical | identical | kept |
| `tests/cases/twist_swing/scene.json` | 6 | nothing | identical | identical | identical | kept |
| `tests/cases/winch_stall/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/cases/world_reactions/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/belt/frictionless/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/belt/near/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/belt/past/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/belt/slack/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/belt/slipping/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/belt/toothed/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/belt/within/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/bend_radius/at_declared/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/bend_radius/at_default/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/bend_radius/below_declared/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/bend_radius/below_default/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/capstan/high/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/capstan/within/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/contact/beside/scene.json` | 11 | nothing | identical | identical | identical | kept |
| `tests/design/contact/coplanar_four/scene.json` | 16 | stay `dummy` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/contact/coplanar_three/scene.json` | 16 | stay `dummy` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/contact/dog_carried_away/scene.json` | 16 | stay `stay` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/contact/dog_carried_in/scene.json` | 16 | stay `stay` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/contact/dog_carried_short/scene.json` | 16 | stay `stay` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/contact/dog_laid_in/scene.json` | 16 | stay `stay` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/contact/friction_face_one/scene.json` | 16 | stay `tie` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/contact/friction_faces/scene.json` | 16 | stay `tie` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/contact/handover/scene.json` | 16 | stay `tie` | within newton_tol, energy, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/contact/handover_tilted/scene.json` | 16 | stay `tie` | within newton_tol, energy, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/contact/on_edge/scene.json` | 11 | nothing | identical | identical | identical | kept |
| `tests/design/contact/past/scene.json` | 11 | nothing | identical | identical | identical | kept |
| `tests/design/contact/seated/scene.json` | 11 | nothing | identical | identical | identical | kept |
| `tests/design/cord_clearance/acknowledged/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/cord_clearance/clear/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/cord_clearance/near/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/cord_clearance/touch/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/display/module_fit/scene.display` | 17 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/display/module_off/scene.display` | 17 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/display/pin_fit/scene.display` | 17 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/display/pin_off/scene.display` | 17 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/display/radii_fit/scene.display` | 17 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/display/radii_off/scene.display` | 17 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/display/screw_inside/scene.display` | 17 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/display/screw_outside/scene.display` | 17 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/display/shape_fit/scene.display` | 17 | nothing | identical | identical | identical | kept |
| `tests/design/display/shape_off/scene.display` | 17 | nothing | identical | identical | identical | kept |
| `tests/design/display/teeth_fit/scene.display` | 17 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/display/teeth_off/scene.display` | 17 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/drum_capacity/past_anchor/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/drum_capacity/to_anchor/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/force/bumper_compressed/scene.json` | 3 | stay `tie`, body `Anchor` | - | - | - | refused by both (exit 65), in the same words |
| `tests/design/force/bumper_touching/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/force/gate_on_rest/scene.json` | 16 | stay `stay` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/force/lid_holds/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/force/lid_weak/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/force/magnet_balance/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/force/magnet_holds/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | refused by both (exit 1), in the same words |
| `tests/design/force/magnet_past_balance/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/force/magnet_rounded_holds/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | refused by both (exit 1), in the same words |
| `tests/design/force/magnet_touching_holds/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/force/magnet_touching_weak/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/force/magnet_weak/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/free_body/floating/scene.json` | 15 | nothing | identical | identical | identical | kept |
| `tests/design/free_body/held/scene.json` | 15 | nothing | identical | identical | identical | kept |
| `tests/design/free_body/loose/scene.json` | 15 | nothing | identical | identical | identical | kept |
| `tests/design/free_body/motor_table/scene.json` | 16 | stay `stay` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/free_body/on_magnet/scene.json` | 16 | stay `cord`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/law/closed_beside_open/scene.json` | 16 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/closed_beside/scene.json` | 16 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/holding_jam_mu0/scene.json` | 16 | stay `stay` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/holding_jam/scene.json` | 16 | stay `stay` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/holding/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/jam_clear/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/jam_down/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/jam/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/liftoff/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/liftoff_under/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/overshoot_linear/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/overshoot/scene.json` | 3 | stay `tie`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/past/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/law/past_seated/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/pin/closed/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | refused by both (exit 1), in the same words |
| `tests/design/pin/law/closed/scene.json` | 16 | stay `stay`, body `Frame`, body `Post` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/pin/law/driven/scene.json` | 16 | stay `stay`, body `Frame`, body `Post` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/pin/law/open/scene.json` | 16 | stay `stay`, body `Frame`, body `Post` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/pin/load/past/scene.json` | 3 | stay `cord`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/pin/load/share/scene.json` | 3 | stay `cord`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/pin/load/under_share/scene.json` | 3 | stay `cord`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/pin/load/within/scene.json` | 3 | stay `cord`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/pin/open/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | refused by both (exit 1), in the same words |
| `tests/design/plausible/dense/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/plausible/tungsten/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/singular/dead_friction_mu0/scene.json` | 16 | stay `stay` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/singular/dead_friction_past/scene.json` | 16 | stay `stay` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/singular/dead_friction/scene.json` | 16 | stay `stay` | within newton_tol | within newton_tol | identical | kept |
| `tests/design/singular/near/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/singular/short/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/singular/toggle/scene.json` | 3 | stay `tie`, body `Frame`, body `Anchor` | within newton_tol, reaction_force, reaction_moment less the stay's own terms | within newton_tol | identical | kept |
| `tests/design/spring/above_solid/scene.json` | 5 | nothing | identical | identical | identical | kept |
| `tests/design/spring/below_solid/scene.json` | 5 | nothing | identical | identical | identical | kept |
| `tests/design/spring/past/scene.json` | 4 | nothing | identical | identical | identical | kept |
| `tests/design/spring/wire_half/scene.json` | 5 | nothing | identical | identical | identical | kept |
| `tests/design/spring/wire_under_half/scene.json` | 5 | nothing | identical | identical | identical | kept |
| `tests/design/spring/within/scene.json` | 4 | nothing | identical | identical | identical | kept |
| `tests/design/stop/beside/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/stop/carried_past/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/stop/carried_seated/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/stop/overlapping/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/stop/past/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/stop/seated/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/twist/past/scene.json` | 6 | nothing | identical | identical | identical | kept |
| `tests/design/twist/taut/scene.json` | 6 | nothing | identical | identical | identical | kept |
| `tests/design/twist/within/scene.json` | 6 | nothing | identical | identical | identical | kept |
| `tests/design/units/gravity_near/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/units/gravity/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/via_angle/fold/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/via_angle/hairpin/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/via_angle/slight/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/via_angle/turning/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/wrap_angle/crossed/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/wrap_angle/enough/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/wrap_angle/inside/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/wrap_angle/outside/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/wrap_angle/small/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/design/wrap_angle/uncrossed/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/fixtures/chain/moved_start.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/fixtures/chain/two_link.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/fixtures/format/every_field.json` | 3 | nothing | - | - | - | refused by both (exit 65), the words differ |
| `tests/golden/budget_cord_chain/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/L5/cycle_down/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/cycle_h0.5ms/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/cycle_horizontal/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/cycles3_h0.5ms/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/cycles3/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/cycle/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/push_lock_shim/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/push_mu0/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/push/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/stroke_lock_shim/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/stroke/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/sweep_mu0.05/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/sweep_mu0.06/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/sweep_mu0.07/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/sweep_mu0.08/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/sweep_mu0.09/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/sweep_mu0.11/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/sweep_mu0.12/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/sweep_mu0.13/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/sweep_mu0.14/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/sweep_mu0.15/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/L5/sweep_mu0.1/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/T1/capstan_120_mu0.1_x0.99/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/capstan_120_mu0.1_x1.01/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/capstan_120_mu0.3_x0.99/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/capstan_120_mu0.3_x1.01/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/capstan_180_mu0.1_x0.99/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/capstan_180_mu0.1_x1.01/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/capstan_180_mu0.3_x0.99/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/capstan_180_mu0.3_x1.01/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/capstan_540_mu0.1_x0.99/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/capstan_540_mu0.1_x1.01/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/capstan_540_mu0.3_x0.99/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/capstan_540_mu0.3_x1.01/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/drum_p0mm/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/drum_p1.2mm/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/faults/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/hang_down/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/hang_oblique/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/hang_sideways/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/step_capstan_x0.5/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/step_capstan_x2/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/step_drum_x0.5/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/step_drum_x2/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/step_hang_x0.5/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/step_hang_x2/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/step_stop_x0.5/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/step_stop_x2/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/step_tackle_x0.5/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/step_tackle_x2/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/step_work_x0.5/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/step_work_x2/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/stop/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/tackle_mu0.2/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/tackle_mu0/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T1/work/scene.json` | 3 | nothing | identical | identical | identical | kept |
| `tests/golden/T2/r4_broken/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `tests/golden/T2/r4_stroke/scene.json` | 3 | nothing | - | - | - | refused by both (exit 65), in the same words |
| `ui/e2e/fixtures/capstan.iscene` | 3 | nothing | identical | identical | identical | kept |
| `ui/e2e/fixtures/carriage.iscene` | 3 | nothing | identical | identical | identical | kept |
| `ui/e2e/fixtures/colour.json` | 5 | stay `frame`, body `Top` | within newton_tol | within newton_tol | identical | kept |
| `ui/e2e/fixtures/counterweight.iscene` | 3 | nothing | identical | identical | identical | kept |
| `ui/e2e/fixtures/elbow.iscene` | 3 | nothing | identical | identical | identical | kept |
| `ui/e2e/fixtures/faults.iscene` | 3 | nothing | identical | identical | identical | kept |
| `ui/e2e/fixtures/issue-0002-minimal.iscene` | 4 | nothing | identical | identical | identical | kept |
| `ui/e2e/fixtures/relay.iscene` | 3 | nothing | identical | identical | identical | kept |
| `ui/e2e/fixtures/shapes.json` | 17 | nothing | identical | identical | identical | kept |
| `ui/e2e/fixtures/spring.json` | 4 | stay `frame`, body `Top` | within newton_tol | within newton_tol | identical | kept |
| `ui/e2e/fixtures/tackle.iscene` | 3 | nothing | identical | identical | identical | kept |
| `ui/e2e/fixtures/turning.json` | 17 | nothing | identical | identical | identical | kept |
| `ui/e2e/fixtures/winch.iscene` | 3 | nothing | identical | identical | identical | kept |

</details>

### The repository's moves

One hand-edited copy of each scene, everything derived from it built
rather than committed, and folders named for what they are.  No behaviour
changed and no golden byte moved in these moves (`regen-golden --dry-run`:
0 of 232 digests, 0 of 32 smoke files).

| Before (1.27.0) | Since 2.0.0 |
|---|---|
| `tests/ladders/` | `tests/cases/` ("ladder" stays the word for how a case enters) |
| `tests/smoke/` (eight runs' outputs, seven scene copies, 3.4 MB of meshes) | `tests/golden/smoke/`: the eight runs' frozen outputs, each run's scene the golden run's of its name; the copies and meshes are gone |
| `tests/smoke/T1/spring/scene.json` (`docs/examples/10-spring`'s scene in the written form, a second copy) | gone: the smoke run reads `docs/examples/10-spring/scene.json`, staged at its old relative path so its frozen outputs do not move (`involve_testkit::SMOKE_DOCS_SCENES`) |
| `tests/fit/` | `tests/fixtures/fit/` |
| `tests/chain/` | `tests/fixtures/chain/` |
| `tests/format/` | `tests/fixtures/format/` |
| `tests/scale/` | `tests/fixtures/scale/` |
| `tests/npz_variants/` | `tests/fixtures/npz_variants/` |
| `tools/golden/` (the `involve-golden` crate, `regen-golden`) | `crates/golden/` |
| `vscode/` | `clients/vscode/` |
| `examples/` (eight packed showcases and `ladders/`, every case packed with its run, 15 MB) | gone: the release folder's `examples/` is built at the release by `tools/pack_examples.sh` from `docs/examples/` and `tests/cases/`, its size cap in the script (an examples asset of its own until rung AN.15b) |
| `examples/README.md` | `docs/examples.md`, packed as the release folder's `examples/README.md` |
| `tools/run_examples.sh` | gone, with the folder it wrote |
| the `.iscene` pack lines in `CONTRIBUTING.md` | gone: one script writes every packed file |
| | `tests/README.md`: each entry of `tests/`, its reader and its writer, and what T1, T2 and L5 name |

1.27.0's examples asset was the last to carry runs: since 2.0.0 the
release folder's `examples/` is the worked scenes alone, since a run's
`summary.md` records its wall time and an archive holding runs could not
be built twice to the same bytes.  A scene there runs in seconds
(`docs/examples.md` gives the command).

The fuzz corpus is minimised with `tools/fuzz.sh --cmin` (`fuzz/README.md`,
"The corpus").  The script runs `cargo fuzz cmin` per target.  Each line of
Involve's own sources that `cargo fuzz coverage` covered before is still
covered after: a line the merge lost is put back with one input it
dropped.  The corpus went from 11,998 files and 25,832,601 bytes (65 MB on
disk) to 9,811 files and 20,802,672 bytes (53 MB), in two passes.  It had
been minimised before each earlier commit, so the merge found little to
drop.  The first pass, every target:

| Target | Files before | Files after | Bytes before | Bytes after | Lines covered before | Lines covered after | Kept |
|---|---:|---:|---:|---:|---:|---:|---|
| `api` | 1720 | 984 | 124247 | 78788 | 17701 | 17701 | yes |
| `container` | 687 | 661 | 4930291 | 4650094 | 2260 | 2260 | yes |
| `container_parts` | 1475 | 1443 | 334933 | 331674 | 513 | 513 | yes |
| `events_csv` | 1430 | 1114 | 508535 | 337418 | 307 | 307 | yes |
| `export_args` | 291 | 289 | 48463 | 48425 | 155 | 155 | yes |
| `fit` | 6 | 6 | 58504 | 58504 | 2567 | 2567 | yes |
| `guides` | 15 | 15 | 156890 | 156890 | 5371 | 5371 | yes |
| `http` | 1730 | 1466 | 1179975 | 775763 | 14900 | 14900 | yes |
| `ivm1` | 27 | 27 | 4417 | 4417 | 50 | 50 | yes |
| `limits` | 3 | 3 | 2664 | 2664 | 12 | 12 | yes |
| `npz` | 1077 | 753 | 8239069 | 5289246 | 2383 | 2383 | yes |
| `scene_json` | 1664 | 1550 | 7039193 | 6443643 | 5293 | 5293 | yes, 1 dropped input(s) put back for their lines |
| `scene_mutate` | 1016 | 750 | 50065 | 39725 | 9459 | 9459 | yes |
| `stl` | 258 | 251 | 405217 | 378374 | 258 | 258 | yes |
| `viewer_mesh` | 599 | 566 | 2750138 | 2480792 | 1065 | 1065 | yes |

The second pass, the three targets whose roots changed after the first
(the spring run's scene read from `docs/examples/10-spring`, the `api` and
`http` roots built before the first input).  libFuzzer's merge is not
idempotent, so it dropped a few more inputs; the lines are counted on the
changed sources, so they differ from the first pass's:

| Target | Files before | Files after | Bytes before | Bytes after | Lines covered before | Lines covered after | Kept |
|---|---:|---:|---:|---:|---:|---:|---|
| `npz` | 753 | 719 | 5289246 | 5027756 | 2386 | 2386 | yes |
| `api` | 984 | 960 | 78788 | 78107 | 17718 | 17718 | yes |
| `http` | 1466 | 1457 | 775763 | 764189 | 14917 | 14917 | yes |

`CONTRIBUTING.md`'s "Layout" and `README.md`'s map of the repository are
held to the tree by `crates/involve/tests/docs.rs`, and `tests/README.md`
to the entries of `tests/` by `crates/involve/tests/files.rs`.

### The named golden move

The release's one named change of the frozen outputs is the rewrite of
every scene by `involve migrate` (rung AN.6). No golden scene had a stay,
so the rewrite moved no golden byte: `regen-golden --dry-run` on the
rewritten tree (`cargo run --release -p involve-golden --bin regen-golden
-- --dry-run`, run in a clean checkout of the rewritten tree; its scratch
paths shown from the checkout's root):

```
regen-golden: rung (none given: a dry run), binary target/release/involve (04a8f563c63f), 58 golden runs in 18.6 s, 8 smoke runs in 0.8 s
cause: (none given: a dry run)
before: no previous outputs (--before DIR names them); the digests' move alone
  the digests file's entries that change: 0 of 232 (old binary_commit ed897f57be80, new 04a8f563c63f)
the smoke subset (tests/golden/smoke/, against its committed files)
  T1/capstan_180_mu0.3_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/drum_p1.2mm               -                        q         0  tension         0  steps 4500, halved 0, Newton 8914
  T1/faults                    -                        q         0  tension         0  steps 200, halved 0, Newton 401
  T1/hang_down                 -                        q         0  tension         0  steps 3000, halved 0, Newton 4915
  T1/spring                    -                        q         0  tension         0  steps 10000, halved 0, Newton 11471
  T1/stop                      -                        q         0  tension         0  steps 2000, halved 0, Newton 2004
  T2/r4_broken                 -                        q         0  tension         0  steps 25, halved 0, Newton 42
  T2/r4_stroke                 -                        q         0  tension         0  steps 2425, halved 0, Newton 7369
  moved: 0 of 32 files
dry run: nothing written (the outputs are in out/golden/04a8f563c63f)
```

At the close (rung AN.16), after the version's bump to 2.0.0 (the version
in `trajectory.npz`'s meta is masked by every comparison), on the last
commit before this section was written (the commits after it touch
`CHANGELOG.md` alone), its paths shown from the checkout's root:

```
regen-golden: rung (none given: a dry run), binary target/release/involve (91aadfd7f244), 58 golden runs in 16.7 s, 8 smoke runs in 0.8 s
cause: (none given: a dry run)
before: no previous outputs (--before DIR names them); the digests' move alone
  the digests file's entries that change: 0 of 232 (old binary_commit ed897f57be80, new 91aadfd7f244)
the smoke subset (tests/golden/smoke/, against its committed files)
  T1/capstan_180_mu0.3_x1.01   -                        q         0  tension         0  steps 2500, halved 0, Newton 5000
  T1/drum_p1.2mm               -                        q         0  tension         0  steps 4500, halved 0, Newton 8914
  T1/faults                    -                        q         0  tension         0  steps 200, halved 0, Newton 401
  T1/hang_down                 -                        q         0  tension         0  steps 3000, halved 0, Newton 4915
  T1/spring                    -                        q         0  tension         0  steps 10000, halved 0, Newton 11471
  T1/stop                      -                        q         0  tension         0  steps 2000, halved 0, Newton 2004
  T2/r4_broken                 -                        q         0  tension         0  steps 25, halved 0, Newton 42
  T2/r4_stroke                 -                        q         0  tension         0  steps 2425, halved 0, Newton 7369
  moved: 0 of 32 files
dry run: nothing written (the outputs are in out/golden/91aadfd7f244)
```

### The budgets

One budgeted scene lost a stay: the `contact` budget's
`tests/cases/contact_coplanar_mixed_mu`, whose bare `dummy` stay and the
`Frame` only it named were dropped. Its run costs 3.2 % fewer
instructions, the stay's two nodes no longer in the Newton solve
(callgrind's `Collected`, one binary in one stage, `--quiet --no-check
--no-pack`):

| `contact_coplanar_mixed_mu` | instructions |
|---|---:|
| before: the stay and `Frame` put back | 23,161,489,320 |
| after: the scene as migrated | 22,418,112,419 |

The budget test on the rewritten tree: `contact` 22,419,001,577
instructions, -2.537 % on its baseline 23,002,478,844 (limit
24,152,602,786); its heap 848,422 bytes (-12.950 %) and 39,398,057
allocations (-4.721 %). Every other budget moved by less than 1 %
(`cargo test --release -p involve --features budgets --test budgets`):
the baselines are not re-based.

**The scale stress budgets are re-based.** The scale families' scenes
are the same scenes, written by `scalegen` as version 19, which the new
reader holds in fewer bytes; at the stress sizes that is 1.6e-3 to
1.8e-3 of the peak heap, past the 1e-3 within which the stress test
holds a run to its `at4gb.csv` row. On one stage (`/tmp/is` and ten
digits, an empty environment, both counters), 1.27.0's binary on the
old layout and this one on version 19:

| | 1.27.0, old layout | 2.0.0, version 19 | difference |
|---|---:|---:|---:|
| chain 5632 `check`: heap (B) | 8,859,008,523 | 8,852,479,465 | -6,529,058 |
| chain 5632 `run`: heap (B) | 3,654,036,500 | 3,647,507,442 | -6,529,058 |
| chain 5632 `check`: instructions | 12,238,091,944 | 12,776,444,208 | +538,352,264 |
| chain 5632 `run`: instructions | 2,217,654,948,055 | 2,218,217,571,304 | +562,623,249 |
| drum 2432 `check`: heap (B) | 6,585,487,226 | 6,579,217,837 | -6,269,389 |
| drum 2432 `run`: heap (B) | 3,757,450,152 | 3,751,180,763 | -6,269,389 |
| drum 2432 `check`: instructions | 7,696,888,301 | 7,992,015,314 | +295,127,013 |
| drum 2432 `run`: instructions | 9,313,896,609,851 | 9,314,205,847,467 | +309,237,616 |
| contacts 2688 `run`: heap (B) | 3,802,207,783 | 3,799,083,891 | -3,123,892 |
| mesh 2490368 `run`: heap (B) | 3,697,158,728 | 3,697,151,200 | -7,528 |

The read (`involve check`, no step) differs by exactly the runs' heap
difference, and by their instructions within 1e-5 of a run: the change
is the reader's, and no step's arithmetic moved. The drum's 4.7 % fewer
instructions than its 1.26.0 baseline came before this release (1.27.0's
own run counts 9,313,896,609,851). The four stress rows of
`tests/fixtures/scale/at4gb.csv` are re-measured, the `[scale.*]` heap
and instruction baselines of `tests/budgets.toml` set to them (the
instructions down with the measurement, so the budget guards the new
reader's work), the limits page's four heaps follow, and the chain's
heap exponent near its largest size is now fitted as 1.965 (1.967),
the rows beside the stress row being 1.25.0's.

### What the viewer draws by default (rungs AN.8 to AN.11)

The owner's decision 3: no presentation mode, one set of defaults, a
switch on each element and one per kind for the session. A scene made of
real parts reads as the parts; a symbol that would draw a part the mesh
already shows is drawn by default only where its body has no mesh or
shape (decision 11), so a scene of boxes and cords stays legible and a
scene of meshes is not drawn twice. The defaults, as `docs/viewer.md`'s
"What the scene controls" gives them (held to `ui/src/symbols.ts` by a
vitest), one row per element kind:

| Element | On a body with a mesh or shape | On a body with neither | Since 1.27.0 |
|---|---|---|---|
| a body's mesh or shape | drawn | - | unchanged |
| a cord's spans | drawn | drawn | `draw` |
| a wrap's sheave, a drum's barrel | not drawn (drawn with the node's `draw: true`, at its `width` or `length`) | drawn | was drawn only on a body with no mesh |
| a spring (`springs[]`, a joint spring) | drawn, as its `form` | drawn, as its `form` | `form`: `helical`, `spiral`, `leaf`, `strut`; a damper at stiffness 0 |
| a screw's thread | drawn | drawn | `draw` |
| a coupling's pitch circles, rack, worm, bevel cones or belt | not drawn | drawn, as its `kind` | was drawn always, as circles in the body's origin plane |
| a pin; a slot's line and pin | drawn | drawn | the slot's line is its `length` |
| a law's profile | not drawn | drawn | was drawn always |
| a law's follower point | drawn | drawn | its mark's `size` |
| a force law's glyph | drawn | drawn | a damper's barrel `length`, a mark's `size` |
| a stop's blocks | not drawn (it still reports its force and is listed) | drawn | was drawn always |
| a contact's mark | drawn | drawn | its `size` |
| a load's arrow | drawn | drawn | new |
| a drive | not drawn (it moves its body) | not drawn | unchanged |

Every element but a body and a drive reads `draw: true | false`, which
overrides the default for that element; the View's Symbols section has
one switch per kind ("as the scene says", "all drawn", "none drawn") for
the page's session, and the view does not move. The data reaches the app
as new last fields of `/api/nodes` (`draw=1`, `form=1`, `sizes=1`,
`loads=1`), written into `ui/PROTOCOL.md`, bounded and fuzzed; the 150
frozen viewer responses hold. A stop between meshed bodies
(`docs/examples/4-lever`, `9-counterweight`, `17-latch`, the shipped
faults example, `tests/cases/winch_stall`) now shows no block by default.

#### Springs as the real spring (rung AN.9)

A `springs[]` entry gains `form`, what the viewer draws it as, and the
sizes only a form reads; no solver, check or output reads any of them.
Each is refused by name where nothing drawn reads it (a spiral between two
points, a form other than `strut` on a joint spring of stiffness 0,
`length` on a coil or a leaf between two points or on a spiral, `width`
off a leaf, `rod` off a strut or a damper) and bounded by the validator
(`length` and `width` DISPLAY_LENGTH, `rod` DIAMETER and under `diameter`).
`/api/nodes` gains `form=1` (each spring's and joint spring's `form`,
`length`, `width` and `rod`, its last fields).

| `form` | On a joint spring | Between two points | Sizes from the scene |
|---|---|---|---|
| `helical` (none given) | a coil about its axis, `length` long whatever its turns | a coil between the ends | `diameter`, `wire_diameter`, `turns` (a joint's `length`) |
| `spiral` | a flat spiral in the plane normal to its axis | refused | `diameter`, `wire_diameter`, `turns` |
| `leaf` | a blade from its point | a blade between the ends | `width`, `wire_diameter` (a joint's `length`) |
| `strut` | a barrel along its axis and a rod | a barrel from the first end and a rod to the second | `diameter`, `rod`, `length` |
| none, stiffness 0 | a damper: a barrel and a rod | (a point spring's k is > 0) | `diameter`, `rod`, `length` |

#### Sizes from the scene (rung AN.10)

The sizes the viewer used to invent are the scene's now. Each element
below gains fields that only the viewer reads; no solver, check or output
reads any of them. Each field is refused by name where nothing drawn reads
it, and each is bounded by the validator: the lengths and sizes by
DISPLAY_LENGTH, `z` and `point` by LENGTH. Where the scene leaves a size
out, the rule sizes it as before, and the tooltip and the card say "the
rule's". `/api/nodes` gains `sizes=1`, which adds each element's sizes as
its last fields.

| Element | New fields | Drawn as | Left out (the rule's) |
|---|---|---|---|
| `slots[]` | `length` | the slot's line, centred on the riding point at the lay | half the scene's size |
| `contacts[]` | `size` | the mark's diameter at its largest force | 2 % of the scene's size |
| `laws[]` | `size` | the follower's mark's diameter | 2 % of the scene's size |
| `forces[]` (a damper's) | `length` | the barrel along its line from `point_a` | half its length at the lay |
| `couplings[]` | `kind`: `gear`, `rack`, `worm`, `bevel` or `belt` | a gear pair's touching pitch circles; a rack's line and its pinion; a worm (`body_a`), a cylinder across its wheel; a bevel pair, two pitch cones from the apex where the axes meet; a belt, two pulleys and the two tangent spans | a rack on a hinge and a slide, a gear pair on parallel axes, pitch circles on crossed axes |
| `couplings[]` | `z` or `point` | the gears' plane: `z` along the first hinge's axis from its body's origin, or through `point`; the other hinge's gear in that plane (a compound arbor's second gear drawn on its gear) | the plane through `body_b`'s origin (a worm's: where its axes pass closest) |
| `couplings[]` | `length` (a rack's or a worm's) | the rack's line; the worm's cylinder | one turn of its pinion; 1.5 wheel radii |

The reader refuses each of these:

- `rack` where neither side is a slide, and any other kind where one is;
- any kind on two slides;
- `z` and `point` given together, or either on two slides;
- `length` on a coupling that is neither a rack nor a worm;
- `length` on a magnet or a bumper.

Two hinges on one axis with a typed ratio (a motion work) are drawn as
two concentric circles, at the pitch radii the scene gives beside the
ratio. "What the scene controls" (`docs/viewer.md`) now has one row for
each coupling kind, 24 rows in all.

#### Loads drawn, and sheaves and barrels on meshed bodies (rung AN.11)

A load has a drawing: an arrow at its point (the scene's `point`, or its
body's centre of mass), along its force at the frame shown, its head on the
point. Every arrow of a run is drawn against one length: the run's largest
load (the largest |F| any load reaches over the run's span, from its first
frame to its last, or a scene alone's 0 to its duration; a row past the
run's end is not read) is 15 % of the scene's size, and every other arrow
its force's share of that. `loads[]` gains `draw` and `color`, read only by the viewer; the
arrows are in the loads' colour (the corner's gravity arrow's) or the
scene's `color`. Each load has a row in a new Loads section of the
Components view, after Stops, with show and hide (kept over a reload), the
pointer on the row marking the arrow and on the arrow marking the row, and
a tooltip saying where it is applied, its force there and its arrow's share.
A load is the stop's peer: the run's card counts the loads shown, its row's
swatch carries the colour picker, and a click on its arrow or its row's name
selects it (its arrow marked, its read-out on the card, its popup, and in a
run its force the plot's quantity and an export column, read from the
scene's table at each frame's time).
The View's Symbols section gains a switch for the loads. `/api/nodes` gains
`loads=1` (each load's name by its place, its body, point and force table;
with `display=1` its `color`, with `draw=1` its `draw`).

A `wrap` or `drum` node that says `draw: true` on a body with a mesh or a
shape is drawn over its part at the node's `width` or `length`, so a
modelled drum shows its winding (the e2e's loads fixture, a meshed drum).

`docs/viewer.md`'s "What the scene controls" gains a row for every element
kind the format has: a body's mesh or shape and a drive (not drawn: it moves
its body), each with no switch, and a load's arrow. A vitest holds the
table to the schema's lists, `friction` and `acknowledged` excepted by name.

### The interference check and its limit (rung AN.12)

A new class of the design check, `interference` (WARN): two bodies'
meshes passing into each other at rest or at a pose of the stroke the
check already builds, its row `A|B` naming the two bodies, the pose and
the overlap's depth in millimetres. A pair that a contact, a stop, a law,
a pin or a slot names is not judged: those parts are meant to bear on each
other. It is a WARN, not a REFUSE: the solver reads no mesh but a guide's,
so the run is a correct scene's run; the picture is what is wrong.

It is pure Rust in `crates/geom` (`interference.rs`): a
triangle-against-triangle test (Moller's) on the two meshes'
bounding-volume trees walked together, every distance read against the
touch tolerance (the scene's `mesh_deflection`, else `design.touch_tol`);
two faces lying flat on each other with both parts on the same side of
them (two parts drawn in one place, a block flush in a wall) are found by
the points either side of the faces' overlap; with no face found, one
mesh inside the other is found by its vertices. The depth is the largest
penetration of a vertex of either mesh into the other (`MeshQuery`'s ray
parity and nearest face).

**Its limit**, written on `docs/model.md`'s "The design check": the depth
is a vertex's, so two thin walls, or two long faces, passing through each
other between their vertices are warned with the depth unmeasured, and
two parts drawn in one place with no vertex inside the other likewise.

Its fixtures (`tests/design/interference/`, held by
`crates/involve/tests/design.rs`), each row's depth derived from the
fixture's own dimensions:

| Fixture | Row |
|---|---|
| `shaft_through_wall` | WARN `Frame\|Shaft`, at rest, 5.000 mm (half the wall) |
| `pin_missing_bore` | WARN `Frame\|Pin`, at rest, 2.000 mm (half the boss) |
| `pin_in_bore` | clean |
| `shaft_short` | clean |
| `arm_into_block` | WARN `Frame\|Arm`, at t = 1 s, 10.000 mm |
| `block_flush_first_on_face`, `block_flush_first_inside` | WARN `Frame\|Block`, at rest, 5.000 mm |
| `parts_coincident` | WARN `Frame\|Part`, at rest, the depth unmeasured |
| `trigger_0052` (report 0052's scene 101) | WARN `Frame\|Anchor`, at rest, 0.700 mm |
| `cordless_0051` (report 0051's scene) | clean: its `Anchor` is clear of the frame |

Its cost (callgrind's instructions of `involve check --json`, before the
class and after): 1.0000 to 1.0007 of before on the meshed docs examples
(13-sheath-core, the largest by mesh bytes, 1.0000), 1.105 on report
0052's six meshes and 1.133 on the fixture whose every face is flush,
under the goal's bound of twice. Over the repository's scenes the only
rows outside its fixtures are `tests/design/contact/handover` and
`handover_tilted` (GitHub #29's meshes, kept as the report gave them),
warned `Frame|Plate` at rest: the trap plate's end runs into the frame
shelf's bevel.

**Three rows the check notes itself** (rung AN.13), NOTED, never a WARN
and never a refusal:

- `law NAME: no point`: "the profile is drawn from the follower's origin;
  give `point`".
- `force NAME: point_a` (or `point_b`): the force law's end is outside every
  mesh of its body, with the distance ("the end is drawn floating off the
  part"), and the mesh's nearest point as the adjustment.
- `CORD/touches nothing`: every node of the cord is on a fixed body and
  outside every mesh (the old stay, where a migrated scene kept one).

### The pages teach the drawn scene (rungs AN.14 and AN.15)

- `docs/building-scenes.md` gains "The scene as the parts": the fixed body
  is the housing and carries its mesh; a moving part's mesh is the part,
  its mass and inertia from the mesh (`involve guides` gives them); a
  spring is the real spring, with the coil formulas for its stiffness
  from wire, diameter and turns, and its `form`; the symbols sit on the
  parts' faces; one clean cycle in `duration`; and a checklist before
  packing. `docs_model.rs`'s
  `the_scene_as_the_parts_states_only_numbers_its_examples_give` holds
  every number the section writes to its source.
- An exemplar, `docs/examples/24-trigger`: report 0052's scene 101's
  trigger group re-made as a scene whose five meshes are written by
  `make.py` in its folder (plate outlines extruded with their bores, the
  firing pin a solid of revolution, the receiver), every body a mesh, the
  coils at their real sizes, no `Anchor` and no stay, with its
  `claims.json` (no WARN, no NOTED). The page walks the checklist on it.
- `docs/scene-format.md` gains "What the viewer draws": each display
  field's row says what is drawn from it, generated from the field's own
  description, the same words the schema carries.
- `docs/mechanisms.md` gains "Where each capability is in the scene", and
  `README.md`'s flow and `ISSUES.md` read against the new format, every
  quoted scene a file a test runs.

### One download, one folder (rungs AN.15b and AN.15c)

A release is one archive per platform, named for the platform and not the
version, so a link to `releases/latest/download/` never goes stale:

| Platform | Asset |
|---|---|
| Linux x86-64 | `involve-linux-x86_64.tar.gz` |
| Linux arm64 | `involve-linux-arm64.tar.gz` |
| macOS arm64 | `involve-macos-arm64.tar.gz` |
| Windows x86-64 | `involve-windows-x86_64.zip` |

Each unpacks to one folder `involve-<version>/` holding the binary as
`involve` (`involve.exe`), `README.md`, `CHANGELOG.md`, `LICENSE`, `NOTICE`,
the documentation as `docs/` and the examples as `examples/`. Until 1.27.0
a release was the binaries named for their targets, the documentation's
tarball and the examples' tarball as separate assets, and `SHA256SUMS`;
those two tarballs are no longer made, and `SHA256SUMS` covers the
archives alone. The reference set stays its own asset.

`tools/pack_release.sh BIN TARGET VERSION OUT` writes one platform's
archive, deterministically (sorted members, dated 1980-01-01, owner 0:0,
fixed modes, `gzip -n`; the zip written with the same dates and modes and
no extra field), and is the one place the names and the folder's layout
live (`--names` prints the four). `tools/release.sh` calls it for the
Linux targets and CI's `publish` and `attach` jobs for theirs.
`tools/pack_docs.sh` is folded into it, and `tools/pack_examples.sh OUT`
writes the folder `OUT/examples/` (its size cap now on the folder
gzipped). `involve help` ends naming `docs/` beside the binary.

The README's Download section (rung AN.15c) is the four badges, each
linking straight to its asset under `releases/latest/download/`, and three
commands per platform (fetch, unpack, `involve version`) with no version
number in them. A new page, `docs/install.md`, says the rest: what the
folder holds, which platforms each release builds, the CPU the x86-64
binaries need, `SHA256SUMS`, putting `involve` on the PATH and building
from source. `crates/involve/tests/docs.rs` holds the section's and the
page's asset names to `tools/pack_release.sh --names` and fails on a
version number in the section. There is no install script: for one static
binary the three lines are all it would do.

### Known limits

- **The interference check's depth is a vertex's** (its section above):
  two thin walls or long faces passing through each other between their
  vertices, and two parts drawn in one place, are warned with the depth
  unmeasured. A scene driven by a load alone has no stroke for the check
  to sweep, so its interference rows cover the lay alone
  (`docs/examples/24-trigger`).
- **The legacy byte-identity walks** (`crates/scene/tests/looks.rs` and
  the `*_leave_every_scene_before_them_byte_identical` walks, ground rule
  2's guards, which this release suspends) still hold that no repository
  scene gives an element's display field that version 17 introduced: so
  `docs/examples/24-trigger` gives its stops, contacts and primer no
  `color`, `depth` or `size`, and the primer is drawn at the rule's size.
- **The trigger's let-go.** `docs/examples/24-trigger`'s energy walk names
  the frames from the sear's release to the hammer's strike as a finding
  (`TRIGGER_LET_GO`, the class of `17-latch`'s `LATCH_LET_GO`): the sear's
  nose, a point, leaves the hook's border within one step.
- **The release examples are scenes alone.** A run's `summary.md` records
  its wall time, so an archive holding runs could not be built twice to
  the same bytes; a scene of `examples/` runs in seconds.
- The bounded faults of 1.27.0 (#10, #39, #40) stand as that release's
  "Known limits" state them.

### What waits

Held for the next goal: the bounded defects of 1.27.0 (#10, #39, #40),
reports 0053 and 0054, and 1.27.0's "What waits" list. Nix's package
(the flake's `packages.default` already builds it) and a container image
are not in this release, and no install script is written: for one
static binary the three lines of each platform are all it would do.

## 1.27.0 - the makers' fourth round (tag `involve-v1.27.0`, 2026-12-19)

This release answers seventeen defects that makers' scenes found: a project of a hundred mechanisms ran them on 1.25.0, and each was measured again on 1.26.0 before it was changed. Fourteen are fixed and three are bounded by name (#10, #39, #40). Two of the fixes have a measured bound past which a run can still stop: a screw lowering a load heavier than its thread's Painleve mass (#35), and two faces parted by a gap at a handover (#29). Every fix has a ladder case, red on 1.26.0 and green now, or a test. The scene format stays at version 18, with no new scene field. events.csv gains one event, `push_lagged`, and two values on `friction_regularized`, `rigid_row` and `rigid_element`. `motor_stall` no longer writes `current` for a motor with no current line. No `involve limits` key was added.

### Added

- Twelve ladder cases, each red on 1.26.0:
  - `law_pawl_recatch` (#32), `law_gear_steady` (#33), `law_seated_drift` and `law_open_reach_halved` (#38), and `law_fine_step` (the escapement at a 1e-6 s step);
  - `determined_rest_fine_step` (#34), `determined_pair_at_bound` (#37), `contact_driven_slip` (#36), `screw_contact_heavy` (#35), `contact_handover_hinged` (#29) and `contact_touch_no_load` (#42);
  - `coupling_lossy_drag_reversal` (#10), which stays on the red list, held by its named stop.

  The eleven green cases are packed under `examples/ladders/`, with their README rows.
- Tests that hold the bounds:
  - `a_self_locking_mesh_stops_where_its_bound_ends_the_stuck_answer` runs seven variants of #10's mesh against the derived bound.
  - `a_hinged_handover_runs_where_its_faces_meet_and_stops_across_a_gap` holds #29's measured gap and face-end stops.
  - `a_press_with_no_law_keeps_its_box_rows` runs the invariant tester's 28 press scenes at h, h/2, h/4 and perturbed, each at or under the tester's halved share.
  - `the_short_coil_fits_at_every_lead_as_one_helix` walks 566 leads.
  - `crates/involve/tests/release_script.rs` holds the release script's exit line.
- Three design-check WARNs:
  - `screw NAME: contact CONTACT`, in the `screw` class: a screw that carries a one-coordinate body through a contact past its thread's Painleve bound, with the load's mass in it. The WARN gives the mass `M*` below which a lowering is steady, 3.365187 kg on `screw_contact_heavy`'s screw. Its adjustment is a damped bumper in the contact's place.
  - `law NAME|contact CONTACT: both closed`, in the `law` class (#44's item 7): a law and a contact closed on one coordinate at the lay. On its fixture that costs a rescued step, 16 halvings and 2427 least-norm directions, against 1, 0 and 39 for its open peer. The design check now lists five configurations.
  - `contacts A|B: handover` is kept for what the step does not settle: two coplanar faces of one patch parted in their plane by more than `solver.stop_past` (1e-6 m) at the lay. Faces that meet or overlap are no longer warned.
- `involve check --lay` lists the point springs and force laws. Each has its kind (`spring`, `magnet`, `damper`, `bumper`), its bodies, its two ends, its laid length, its rest length and its tension at the lay, positive a pull and a push negative. The tension equals `tendon.npz`'s frame 0, bit for bit, on every docs example with tendons.
  - `--json` gains a top-level `springs` array. `KEYS` gains `springs`, `kind` and `bodies` (15 to 18), and no key is renamed.
  - `--lay-svg` draws each spring as a line between its ends in every view.
  - Joint springs are not listed.
- New lines in summary.md:
  - The regularized count line names the first regularized step's time and the rigid step's worst row there.
  - A line `largest creep past its bound` compares a creep past `solver.soft_creep` with the bound and gives the load's share of it. #41's control reads 0.000922 m, 922 times 1e-6 m, at up to 1 - 2.34e-12 of the bound.
  - Each softened row has its own line: steps, slip at its bound, creep below it.
  - `N steps at the halving's floor solved on a thread's push of the step before ...` names the first such step, the screw and the contact pushing it hardest.
- The event `push_lagged` in events.csv, at the first step solved on a thread's push of the step before, with `contact`, `h` and `how` (`rigid` or `regularized`). The telemetry event `solver.push_lagged` and the counter `push_lagged` go with it. stdout's count line gains `, N on a thread's push of the step before`.
- `friction_regularized` gains `rigid_row` and `rigid_element`: the rigid step's worst row, often not a friction row. The viewer's sentence for the event names it after the body.

### Changed

- `motor_stall` no longer writes a `current` key (it wrote `current=nan`) for a motor with no current line (#43), in events.csv and in summary.md's list of events. A motor with a current line writes `current=` as before. This is the release's one named output change.
- A stop's message says what kind of stall it is, where it can tell:
  - A load row whose residual is its whole load reads `its whole load: an active-set cycle (the row's force set and released in turn), which a larger newton_tol or a smaller step (tendons.settings) may settle`, in place of the floor ratio (#40).
  - A self-locking mesh's loss row at its box's corner reads `at its friction's corner (...): a self-locking mesh driven past its hold, which neither newton_tol nor a smaller step settles` (#10).
  - Under `strict`, a stop where the halving floor's last try on the thread's lagged push would have run says that try was withheld too.
- A law with friction scales its rows by the heavier of its two coordinates' masses, `h^2 / max(m_a, m_b)`. Since 1.24.0 it had used its follower's mass. A law without friction is unchanged (#32).
- At a catch (the law open at the step's start), a law's friction row whose trial points to an inconsistent slip (Painleve's) takes its stick branch. This applies in the rigid step, with both coordinates free (#32).
- The determined rule:
  - A closed law's follower's stuck contact tangent is kept first (#33).
  - A contact tangent at its bound is judged again against the fixing rows and every kept row: after the joints' rows where no law row is engaged (#37), before them where one is.
  - A determined row is at rest within the rate its fixing rows resolve, read from their gaps' float floor (#34).
- A loaded seated gap past `solver.gap_hold` in a hold is brought back to the band by twice `newton_tol` times its row's scale a step, never snapped to 0. It stands at most `gap_hold + newton_tol gam` from zero. A law's reach is `gap_hold + newton_tol gam` (#38).
- A law's engaged rows are among the rows a stalled step is accepted with at their float floor. At a knot where both rows are engaged, each row's reach is both lines' together.
- A contact's tangent on a direction only the drives move slips at its bound against the drive. Before, it carried nothing. A coplanar patch slid by its drives alone takes each member's `mu lam` against its own slip. The `drive` column carries that friction (#36).
- A screw's thread reads its contacts' push within the step, as a column on the contact's multiplier, where from 1.23.1 to 1.26.0 it read the push of the step before. Where the halving's floor fails a step that pushes a thread, the step is tried once more on the push of the step before, and the run says so. That try does not run under `strict`. The world slide keeps the lag (#35).
- A handover between faces of two bodies that move apart is solved as one patch over the overlap. The carrier keeps its rows, the load moves in the crossing's step, and a face let go is held open while its corner stands in the part (#29, #25's faces).
- A contact's close and open are judged against a derived zero, `gap_hold / gam + newton_tol` (5.34e-7 N on `contact_touch_no_load`), where 1.26.0 used 1e-8 N at the default `newton_tol` (#42).
- A least-norm `loop_singular` spell that restarts within one output frame's clock steps is one spell, so one row (#37). The count now depends on `output_rate`.
- The pages (#44): a drum's static moment for a cord laid at a pretension and the sign of `d`; a table-driven screw's thread, `N = W cos(lambda)`, with its friction and drive forms; a lossy mesh's catch at a driven `body_a`, `(1/2 + c) J w^2` in `balance`; `wound`'s nearest-turn rule; a fitted face's `point` is its corner; spring sizes describe a helical coil; the worm's exemption in `pitch_radius_a` and `teeth_a`; `duty_cap`; the shape WARN's diagonal about the solid's centre; a pawl riding its face down writes no law events; the four kinds of rows that still take least-norm directions. Each number a page adds is held by a test.
- `docs/model.md` says how an open cord's slip on a turning wrap hands the given-up rest length to the segment behind and softens it (#39). It also says that a normal row as the rigid step's worst row can still be rescued by the regularized fallback (#38). The `newton_tol` row of `docs/scene-format.md` follows "Choosing `newton_tol`".
- `tools/release.sh` ends every run's log with `release.sh: exit N` and keeps the run's own status. 1.26.0's second release log had no exit line.
- README, CONTRIBUTING.md (with ISSUES.md for bug reports and requests) and the pages were rewritten for the public repository. STABILITY.md is retired, and `fuzz/README.md` is the crash-class register. This file is condensed to what each release changed.
- Packed example runs moved: `law_wedge_lock`, `soft_jam` and `soft_cup` (the two new event values), `contact_latch_trip`, `escapement_catch`, `escapement_strike` and `thread_pushed`. `regen-golden --dry-run` moved 0 of 232 digest entries and 0 of 32 smoke files after every change in this release.
- Three costs this release's rules put on every step of a scene with many contacts were removed at the close, each the same numbers: the determined rule's rest band (#34) walked every earlier row's combination where a row's share in it is exactly zero, and kept the combinations dense, `n^2 / 2` doubles for `n` rows; the handover (#29) placed two faces for every pair of engaged contacts before asking whether they are on one body; and the contacts' event zero (#42) read the train's masses once a contact a frame. The stress test's largest contacts scene (2688 pins on one face) ran 290,613,001,292 instructions at the first close, 1.0576 of its budget, and runs 275,673,042,774 (1.0033), its peak heap 3,831,076,903 B (7.6e-3 from its measured row) and now 3,802,207,783 B (1.0001 of its budget). Its baseline, re-counted on this host from 1.26.0's commit, read 274,773,586,189 (1e-7 from the budget), so the budgets stand. Each cost was bisected to its commit at 672 pins: the rest band +3.86 %, the handover +2.60 %, the zero +0.65 %.
- `regen-golden --dry-run` at the close, on the release binary of 14bb8298, the last commit that changes the product's source (its print, the per-run lines of 58 golden and 8 smoke runs left out; every smoke file's `q` and `tension` moved 0):

  ```
  regen-golden: rung AM.19, binary .../target/release/involve (14bb82986724), 58 golden runs in 16.0 s, 8 smoke runs in 0.7 s
  cause: the close: the contacts stress budget restored, no output change
  before: no previous outputs (--before DIR names them); the digests' move alone
    the digests file's entries that change: 0 of 232 (old binary_commit ed897f57be80, new 14bb82986724)
    moved: 0 of 32 files
  dry run: nothing written (the outputs are in .../out/golden/14bb82986724)
  ```

### Fixed

- **A recliner's pawl re-catching a tooth (#32).** 1.26.0 stopped at 0.427785 s on the law row of `ratchet` (residual 10.8, 2.18e9 times its floor), and so did every release from 1.24.0. Its full scene now runs to its end: 28000 steps, none halved, and 19 law events, as on 1.23.1. `law_pawl_recatch` runs at its step, at half of it (56006 steps, 6 halved) and at a quarter. 1.26.0 stopped at half its step at 0.4563 s.
- **A wringer's gear chattering under a steady load (#33).** 1.26.0 wrote 412 law events and stopped at 4.6071 s on the law row of `top_gear` (0.0346, 1.21e4 times). The scene now runs its 5.0 s with 4 law events, as 1.23.1 did. After it seats, the gear closes once and never opens. It halves 3 steps where 1.23.1 halved 25. The law's force equals the load's torque over the gear's lever to 2.6e-6 N m over 2424 frames. At `newton_tol` 1e-8 it also runs to its end, which no release from 1.23.1 to 1.26.0 did.
- **A hammer's sear held at a fine step (#34).** 1.26.0's hook normal flipped between 5.12464, 4.74029 and 4.40957 N over the hold (287, 200 and 13 of 500 frames), with friction up to 1.537 N. It now reads 4.74029 N on every frame, and the friction is 0. The rest band is `2 FLOOR_ULPS ulp(0.054) / (h x)` = 1.73e-10 rad/s, against the stick's own 1.1e-11 rad/s, which the hammer's resting rate of 6.58e-11 rad/s passed. A slip driven at 1e-11 m/s and up still carries its bound.
- **A floor jack's screw raising through a contact (#35).** On 1.26.0 the tip's normal ranged from 0 to 758 N and the thread's friction from -10 to -1312 N, with 659 contact events. `screw_contact_heavy` now holds 360 N, -628.6698 N (the square thread's) and one event. On the full scene, the thread's friction reads -633.11 N against the bumper control's -637.47 N. The 0.7 % between them is the arm's tilt (cos theta at 0.065 rad). Lowering past the thread's Painleve mass is bounded (Known limits).
- **A pad driven along its face (#36).** 1.26.0 put no friction on a contact whose slip the drives alone make (0 N on the case, 9.07e-22 N on the full scene). It now carries `mu N`, 0.05886 N on the case, and `slide` books `mu N v t` (5.886e-4 J). The plunger's finger drive reads 0.428 N, where it read 0.00826 N. A coplanar patch of 2, 3 or 4 tips on such a drive slides at its members' bounds with no patch re-solve.
- **A gripper's two pads, one at its bound (#37).** 1.26.0 wrote 1486 `loop_singular` rows and took 2539 least-norm directions on the full scene (838 and 3768 on the minimal). Both now write 0 and take 0. The pads' forces are unchanged to 5.1e-9 N friction. The invariant tester's two-press scene takes 1 least-norm direction where 1.26.0 took 596.
- **A lock's pin seated as its gap drifts (#38).** 1.26.0 halved 8 steps and regularized one on the minimal scene, and the `strict` control stopped at 1.5054 s on the law row of `bitting3`. All four scenes now run rigid to their end, 16000 steps, none halved. The seated gaps stay within `gap_hold + newton_tol h^2 / m_pin` (1.170e-12 m at the case's step, 1.043e-12 m at half of it). The regularized summary now names the rigid step's worst row, which `strict` stops on.
- **The escapement at a 1e-6 s step.** 1.26.0 stopped at 0.5 s of 0.9 s, after 161 s of computing, on the law row of `catch`, 21.2 times its floor. It now runs to its end: 900000 steps, none halved, 90.7 s, with its strikes at 0.232736, 0.432736 and 0.632736 s. `escapement_strike` at its own step derives 0.232737 s. The step was a third of the crossover, `h_c = sqrt(m |f'| ulp(q_a) / newton_tol)` = 2.98e-6 s. The same fix lets #40's clock run at half its step, where 1.26.0 stopped at 4.586813 s.
- **A regularized run's summary (#41).** 1.26.0 printed the largest creep (0.000922 m on #41's control) beside its 1e-6 m bound, with no comparison and no row other than the largest. summary.md now says the creep passes the bound and by how much, names the rigid step's worst row and gives each softened row's line (Added).
- **A touch under no load (#42).** A 3.95e-8 N touch wrote a `contact_close` and a `contact_open` at 0.273 s and 0.274 s, after the real catch (four events). Now there are two, the catch's.
- **A stall with no current line (#43).** `motor_stall` wrote `current=nan` (Changed).
- **The pages (#44).** The twelve items of #44's report, and the fifth design-check configuration (Changed, Added).
- **#25's faces and #29's can handed between faces.** On 1.26.0 #25's faces scene stopped at 1.865352 s on the can's momentum row (7.66e14 times its floor). It now runs to its end: 45040 steps, 40 halved, the handover at 1.866 s. #29's full scene stopped at 1.835891 s on the trap's friction row (2.1e10 times). It now hands the can over at 1.866 s and runs on to 3.122833 s, where it stops on a separate fault (Known limits). `contact_handover_hinged` stopped at 0.110766 s on 1.26.0. Its loads now equal the rolling's to 2e-8 N, and the shelf's open and the trap's close fall in the crossing's frame. #25's pin side has run since 1.24.0, and `law_pin_lay` holds it. Both of #29's minimal scenes still run.
- **A one-turn coil of 16 stations (1.26.0's known limit).** `involve guides` now fits it as one helix at every lead from 0.003 m to 0.07725 m. On 1.26.0's fitter 10 of 566 leads missed, scattered from 0.0500 to 0.0583 m. The section's window now opens at the middle of the widest gap rather than at a vertex, so the wrap's rounding moves no vertex a pitch.
- **A long spring name in `check --lay`'s table.** The name and body columns are sized from the longest entry, 16 at least.

### Known limits

- **A self-locking mesh driven the way its load pulls (#10, bounded).** A mesh with efficiency under 1/2 stops the run once the motor's torque at rest reaches `(c - 1) |ratio| (G + D)`, with `c = 1/eta - 1`, G the load and D a friction's bound on `body_b`. The stop's words name it, and neither `newton_tol` nor the step settles it. It never stops before the bound. In four of the five held variants it stops within the floor's step of it: 0.201463 s against 0.2014626 s on `coupling_lossy_drag_reversal`. In a 210-variant sweep a stop came up to 6.7 ms after its bound, some of them off the corner with the floor's words. The way round is an efficiency of one half or more: #10's full scene runs at 0.5 (40011 steps), and as made it still stops at 1.343513 s, at the corner of `worm`'s loss row (0.00451 N m).
- **An active-set cycle (#40, bounded).** A law row locked on a dead face, whose iterates set and release its force in turn, can stall. On #40's clock the `exit` law carries 4.08e-5 N m at 7.1678 s, where the gap takes two values 1.8e-14 rad apart, about 20 times the engage band. With `strict` the run stops there and names the cycle. Without it, one regularized step takes it (two on 1.26.0), and the run takes 2.6 times the control's wall time (4.4 on 1.26.0). At ten times the default `newton_tol` no step is regularized. At half its step it runs, at 43 times the control's wall time (187.5 s). The cycle is read from the last iterate only (`r_i == x_i` to the bit); a stall that ends on another arm keeps the floor ratio's words.
- **A belt or cord slipping on a turning wrap (#39, bounded).** The page states that a slipping open cord gives up rest length to the segment behind its marker and softens it. A segment can run out and stop the run by name. The rezone that would keep the marker in place waits.
- **A screw lowering a load through a contact past `M*` (#35).** Lowering, the thread's mass on its travel turns negative past `M* = I (1 + mu_eff tan(lambda)) / (r^2 tan(lambda) (mu_eff - tan(lambda))) - m`, 3.365187 kg on the case's screw, and the continuous model has no steady lowering. A run shows that at a fine enough step. At the case's step a 50 kg ram cycles: 282 events, with `balance` 0.1146 J. At a coarser step the step's own damping hides it: the cycle grows only where the negative mass passes `c h / 2`, c the motor's damping on the travel. Where the halving's floor fails, the step is solved on the push of the step before (14 steps for 50 kg at an eighth of the step) and summary.md, stdout and events.csv say so. The WARN cannot tell a raise from a lowering, and follows only one-coordinate bodies on the world. A damped bumper in the contact's place runs steady, its thread's friction at 611.1595842 N. With two pushed screws the named contact is the largest push, and no test holds that choice.
- **A gap between faces at a handover (#29).** Two coplanar faces parted in their plane by more than `solver.stop_past` (1e-6 m) can stop at the crossing. `contact_handover_hinged`'s can, crossing at 0.125 m/s, ran with gaps up to 6 micrometres and stopped from 7. The design check warns of every gap over 1e-6 m, so a gap of 1 to 6 micrometres is warned and runs. The rule judges rectangles only, not an annulus.
- **A part rolling off a face's end with nothing below.** A patch a load carries past a face's border, with no coplanar face under it, stops at the border, though `docs/model.md` said it rounds the corner and goes on. 1.26.0 stopped there too. #29's re-cut with the trap's contact out, or its plate 1e-5 m below the shelf, stops at 0.128002 s on the shelf's contact row. With the plate 1e-5 m above, the can strikes the plate's border and stops at 0.106870 s on the trap's friction row. No WARN names it.
- **#29's full scene stops later.** It runs past its handover and stops at 3.122833 s, with the can at rest in the bin against `stopper`, on the can's momentum row (1.55e15 times its floor). This is a separate fault. A part rolling on a door whose seat yields can also stop after the handover from some starts (0.134451, 0.282144 and 0.333377 s from three).
- **#33's gear opens once more at a finer tolerance.** At `newton_tol` 1e-8, and at half the case's step, `top_gear` opens once and closes about 160 ms later (3.9075 to 4.0694 s). In a cycle the law's held gap is not pulled back: it reached 1.02e-9 rad at 1e-6 and 4.19e-11 rad at 1e-8, and the gear stays closed. `law_gear_steady` runs at 500 frames a second, so that its pack fits the examples' size cap.
- **#32's rule acts only at a catch,** in the rigid step, with both of the law's coordinates free. A stick past its bound by more than `newton_tol` is halved, and at the floor the run stops by name; no case reaches that. `soft_jam` takes 1325 Newton iterations where it took 825, for the same answer.
- **#38's seated gap sits at its bound by construction,** about 1.5e-17 m inside it on the rotated case. Holding it costs iterations: `contact_latch_trip` takes 1310 Newton iterations where it took 1034. Outside a hold, a loaded gap past the band still snaps to 0, as on 1.26.0.
- **#34's band counts the fixing rows' float floor, not their Newton tolerance.** With the tolerance counted, a creeping head read as rest. A loop's rows add no resolution of their own. The case's Newton iterations rose from 5970 to 6838, and `contact` budget scene's instructions by 1.7 %.
- **#37's second pass covers contacts.** A joint's drag at its bound beside a contact at its bound still repeats the stick: the two-press scene's one least-norm direction. With an engaged law row the pass runs before the joints' rows. The spell window is one output frame's clock steps, so holds that restart further apart write a row each. `determined_pair_at_bound`'s energy walk is a finding at every frame: a 4.68 g carriage pressed through a 2000 N s/m damper has a time constant of 2.3e-6 s, under the step.
- **#36's spun patch is held to the box law,** not Coulomb's circle. Its moment is `mu N 2a`, against the circle's `mu N a sqrt(2)`. With unequal `mu` on four tips the normal split is indeterminate, and the friction follows the split the step picks: 4.814e-4 J against an even split's 4.905e-4 J.
- **A step under a law's crossover costs iterations:** 8.0 Newton iterations a step against 1.4 at the escapement's own step. The crossover grows as the driver turns, since `ulp(q_a)` doubles with each binade.
- **#42's zero has a step bound.** A contact whose steady load is under `gap_hold m / h^2` reads open, so a body resting by its weight alone reads open at a step under `sqrt(gap_hold / g)` = 3.19e-7 s. The viewer still judges a contact closed at any normal force above zero, and at 3.95e-8 N it disagrees with events.csv.
- **#41's per-row lines list only rows with a bound.** A row with no bound in every regularized step is named only as the rigid step's worst row.
- **The fifth configuration's WARN is judged at the lay only.** None of three lays built to stop on its configuration stopped, on 1.27.0 or 1.24.0. Its ground is the measured cost.
- **#44's sentences.** Spring sizes describe a coil only, and a spiral, reed or damper is drawn as a coil. No output counts a riding pawl's clicks, or names the rows that took least-norm directions.
- **`check --lay` leaves out joint springs.** They have no line and no laid length. A damper's tension at the lay is always 0, and a bumper's is 0 unless it is laid with a `preload`.
- **Helices at other station counts.** A one-turn coil of 15 stations is unfitted from 0.01531 to 0.01648 m, and one of 32 from 0.07125 m up, on 1.26.0 and on 1.27.0 alike.

### What waits

- The export command's mesh cap, sized from the zip directory (export reads no mesh).
- The address reckoning's dense-pass term, measured rather than floored at 846,200,832 B on a scene with a curved guide.
- A cheaper acceptance at a coarse row's float floor (`chain_catch` pays `newton_max` iterations at each such step).
- The freed line-search trial.
- Deflating `tendon.npz`.
- The least-norm decomposition on the local candidate branches.
- Sparse storage for the Newton system.
- #39's rezone, which would keep a slipped belt's marker still (it walks about 1.3 mm a grip cycle).
- #10's jam branch, for a self-locking mesh driven past its hold.
- A part rolling off a face's end with nothing below it, and #29's full scene's stop in the bin.
- A test of the lagged push's largest-push choice with two pushed screws.

## 1.26.0 - what a scene costs, measured and bounded (tag `involve-v1.26.0`, 2026-12-16)

This release measures how a scene's cost grows with its size, makes the solver cheaper in instructions and allocations, and refuses by name, before it starts, a scene that would exhaust the machine's memory. Every budget is an instruction, allocation or heap count; no test asserts wall time. The scene format stays at version 18, with no new viewer endpoint, parameter or event.

### Added

- `tests/budgets.toml` gains three class scenes (`contact`, the mixed-mu case; `mesh_heavy`, the L5 cycle to 0.1 s with the start checks on; `cord_chain`, sixteen pendulums linked by 15 cords) and `[heap.*]` (peak heap) and `[allocations.*]` sections beside the instruction counts.
- The startup of `involve serve` is held as a count: 295,409,180 instructions and 3,605,883 bytes read up to the last byte of the first IVF1 chunk.
- `involve-testkit`'s `scalegen` writes four scene families from a size N (a chain of N pendulums, N cords over one drum, N contacts on one face, a mesh of N facets under one guide), and `tests/scale.rs` checks each at four sizes.
- A stress test, `cargo test --release -p involve --features budgets --test scale`, runs each family for one step at its largest size under 4 GB of heap.
- `involve limits` gains a `scale` section (each family's largest size, heap and growth exponents) and the keys `mesh.memory_most`, `mesh.facet_bytes`, `mesh.facet_bytes_checks`, `mesh.facet_address_checks`, `mesh.facet_address_run`, `run.address_floor`, `start.guide_samples_most` and `start.guide_sample_address`.
- A cap on a scene's mesh memory, `mesh.memory_most`, 4 GiB (4294967296 B). Each mesh is sized from its STL before it is read, at 429 B a facet with its tree, and `involve run --dry-run` prints the meshes' total after the frames' line.
- On Linux, `involve run`, its dry run and `involve check` read `ulimit -v` from `/proc/self/limits` and reckon the run's address space: a floor of 147 MiB, plus 1,876 B a facet with the start checks (446 B without), plus 165 B a sample of the largest guide. `--no-check` is offered only where its own need fits.
- The fuzz target `limits`, for the `/proc/self/limits` reader.
- Resource drills in `crates/involve/tests/resources.rs` (full tier). A run killed with SIGKILL leaves its folder empty and the next run exits 0 without `--force`; a run one KiB under its reckoning is refused (exit 2) and at it runs (exit 0); a full disk leaves no file under a final name and exits 74.

### Changed

- The solver is cheaper. The budget scenes under callgrind, against 1.25.0:

  | budget run | instructions | allocations |
  |---|---|---|
  | `r4_stroke` | -17.62 % | -66.91 % |
  | `r4_stroke_checked` | -17.24 % | -66.53 % |
  | `mk2_cycle` (to 2.6 s) | -7.55 % | -72.12 % |
  | `contact` | -1.76 % | -4.75 % |
  | `mesh_heavy` | -8.73 % | -63.76 % |
  | `cord_chain` | -16.82 % | -47.27 % |

- The Newton loop reuses its routes, segments and work rows from one evaluation to the next. Every value is written as before, in the same order.
- The route check keeps the candidate faces of a mesh walk while a span has not moved in its body's frame, and the monitors build an event's detail only when an event fires.
- `involve run X.iscene` with the pack on copies each deflated scene member into `X.isim` raw when its header is the one Involve's own writer gives; any other member is read, its CRC checked and deflated anew. On `examples/drum.iscene` the pack's share fell from 10.31 % to 0.69 % of the run's instructions.
- Output bytes moved for the capstan fix below: 45 of 232 digest entries (14 L5 runs), 0 of 32 smoke files, and the example runs of `capstan_short_span`, `handover_corner` and `chain_catch`. The budget `mk2_cycle` was re-based for it (+6.06 %).
- A scene whose meshes pass `mesh.memory_most` is refused, exit 2, by `run`, `run --dry-run`, `check`, `pack` and `guides`, before a mesh is read. No shipped or reference scene does (the largest is 3.16 GB, 74 % of the cap).
- On Linux, a run whose reckoned address space passes `ulimit -v` is refused, exit 2, before a mesh is read.
- A guide whose samples would pass `start.guide_samples_most` (2^24) is refused, exit 65, with the count, before a sample is made.
- `--lay-svg`'s view labels never fall below 10 px (7.5 pt); a narrow view takes a shorter label.
- A release may carry only the two static Linux binaries. The macOS arm64 and Windows x86-64 binaries are built on request and attached to the release with their checksums.

### Fixed

- A capstan of many turns wound into a very short span made the solver halve its step over and over, since the span's tension, scaled by `e^(mu theta)`, could never fall under `newton_tol`. A coarse span is now weighed by its nodes' capstan factor, and a stalled step there stands when every row is at its float floor or under `newton_tol`. On the minimal scene of that fault, halvings fell from 413 to 317 and rescues from 284 to 65.
- `involve guides` now prints a helix on steep coils where 1.25.0 printed none at some leads. On a 48-station drum groove the measured steepest lead is 0.04624 m on 3 chords and 0.04219 m on 4 chords.

### Known limits

- A case that sits at a coarse span's float floor for many steps pays `newton_max` (30) iterations at each. The ladder case `chain_catch` takes 4.6 times its former Newton iterations.
- The short-span capstan scene still halves 317 steps and is rescued 65 times; what remains comes from the slack corner and the first solve's method.
- The address reckoning errs toward refusal. Under a `ulimit -v` between about 14 and 147 MB every scene is refused by the floor alone, and a scene with a curved guide whose dense judgment pass could run is reckoned at no less than 846,200,832 B, so `docs/examples/13-sheath-core` is refused under 600000 KiB though it very likely fits. Below about 14 MB the process aborts before `main`. On macOS and Windows the limit is not known.
- The mesh cap counts the tree and leaves out the start checks' guide judgment, which peaks at 1,462 B a facet, so a scene under the cap can peak at about 3.4 times the printed total. `serve` takes no cap (the viewer's cache evicts), and `export` reads no mesh.
- The dense Newton system sets the memory law at scale: about 3 (4N)^2 8 B at the line search's peak for N contacts, and the heap grows as N^1.97 (chain, drum) and N^1.99 (contacts). The largest sizes under 4e9 B of heap are a chain of 5632, a drum of 2496 cords, 2752 contacts and a mesh of 2,621,440 facets.
- The stress test counts the CPU's own instructions, its baselines are one CPU's (i7-12700K), and it refuses by name on another. It needs `kernel.perf_event_paranoid` at most 2 and `cc`, takes about 28 minutes, and CI does not run it.
- A member another writer deflated at another level with the level bits left 00 is copied as that writer deflated it; the content is the same and the `.isim` bytes differ from the deflating writer's.
- The steep-helix bound's derived bracket is wide (0.04275 to 0.05637 m on 3 chords), and a one-turn coil of 16 stations still misses at 0.0618 m.

## 1.25.0 - a scene's guides from its mesh (tag `involve-v1.25.0`, 2026-12-15)

This release fits a scene's guides from a body's STL, so the numbers a guide needs come from the part instead of a ruler. It also ships the scene format as a JSON Schema, gives every refusal a field path and an adjustment, and prints the laid scene as text or a drawing. No golden byte moved (0 of 232 digest entries), and the scene format stays at version 18.

### Added

- `involve guides MESH.stl [--deflection D] [--kinds K,...] [--json]` fits a mesh and prints a JSON array of `guides[]` entries named `KIND-K` (`face-1`, `bore-2`), ready to paste and trim. Stderr gives the `mesh_deflection` (inferred or given), a line a patch with its residual, and the withheld and unfitted facets. Exit statuses are `involve check`'s: 0, 64, 65, 74.
- The fitter reads facets turning by less than `fit.curve_dihedral` (0.5 rad) as a curve's chords. A plane region becomes a `face` (with an `aperture` for each round hole), a region about one axis a `cylinder` or `bore`, a smooth band a fillet or torus `edge`, a sharper dihedral a sharp `edge`, a bore's exit into a face a `rim`, and a drum's groove a `helix`. A curve needs at least `fit.arc_chords_least` (3) chords.
- The tolerance is the mesh's chordal deflection, given with `--deflection` or inferred from the largest curved patch's sagitta, and never below the float32 floor of its vertices. A mesh whose inferred deflection passes 1e-2 m is refused, exit 65, with a remedy.
- Every guide is judged by `guides_on_mesh`'s own rule before it prints, so a printed guide passes `involve check` on its mesh. One the rule refuses, or one past `fit.patch_samples_most` (2^24) samples, is withheld and named on stderr.
- Where a closed mesh is one cylinder or one box, stderr and `--json` also offer the body's `shape`.
- `guide_off_mesh` names the fix. `involve check` and `pack` print the nearest fitted patch of the guide's kind and the entry it would be, or by how much the guide's range runs past it. `check --json` writes `{"refused": N, "guide_off_mesh": [...]}`. `involve run` prints no hint.
- `involve schema` prints the scene format as a JSON Schema (2020-12), shipped as `docs/scene.schema.json`. It refuses only what the reader refuses. The VS Code extension uses it for `scene.json` and `*.scene.json`.
- Every reader, tendon model and start-check refusal ends with `; adjust: ...`, for example `bodies[1](B).mass: expected a mass >= 1e-6 and <= 10000 kg; found -1.0; adjust: raise it to 1e-6 kg or more (the value with its sign flipped, 1, is inside)`. The `path: expected X; found Y` prefix is unchanged.
- `involve check SCENE --lay` prints each route's node places, each segment's length, rest length and tension at rest (frame 0), and each contact's gap, as a table or under `--json`. `--lay --design` is refused (64).
- `involve check SCENE --lay-svg FILE` writes the lay as three orthographic views (front, top, side, third-angle) in world metres.
- The `involve limits` section `fit`, with `curve_dihedral`, `f32_unit_roundoff`, `vertex_roundoffs`, `arc_chords_least`, `patch_samples_most`, `hint_samples_most` and `helix_chord_turn`.
- The fuzz targets `fit` and `guides`, and a fit ladder of seven cases under `tests/fit/`, written by `involve-testkit`'s `meshgen`.
- `docs/building-scenes.md`'s step 8 derives a post's guide with `involve guides` and shows the hint a millimetre off.

### Changed

- Every numeric field of a guide is held to the format's coordinate bound, 1 km either way, where before only its `point` was. A scene with a guide radius or range past 1000 m is refused by name.
- A few refusal messages were reworded alongside the adjustments; no path, expected value, found value or exit status changed.

### Known limits

- Recall on freely tessellated exports is low. Of the 1082 guides the reference scenes give, `involve guides` prints a match for 99 (9.1 %) at the inferred deflection and 171 (15.8 %) at 5e-7 m.
- A `rim` on a cylindrical `surface` is not fitted; a rim is printed only where a bore meets a plane face.
- A helix's crest (`crest`, `crest_z0`, `crest_z1`) is never printed. Blade grooves with vertices at chord midpoints and the reference drums print no helix.
- The smallest fitted lead is `span / (1 - width / pitch)`. A steep lead may print no helix at some leads (fixed in 1.26.0).
- No fillet or torus is fitted on a shipped or reference mesh, since a CAD blend round a corner is no single extrusion. Past 1024 chords a fillet prints as faces.
- A coarse part about 1 m across can be withheld whole by `fit.patch_samples_most`.
- A hexagonal prism's caps are withheld at the inferred deflection; with `--deflection 1e-3` all eight faces print.
- `--lay` prints cords and contacts only; point springs and force laws are left to the viewer.
- The hint reads the guide's kind and place and ignores its angle ranges.
- The schema leaves four rules between fields (`CHAIN`, `PIN_GAP`, `AXES_PARALLEL`, `CLEARANCE`) to `involve check`, and holds a size limit at the top only.
- The fitter peaks at about 1.2 GB resident on the reference set's largest mesh (2,659,610 facets).

## 1.24.0 - a run that finishes, and says what it gave up (tag `involve-v1.24.0`, 2026-12-14)

A run that used to stop with "the step does not converge" now finishes, and says what accuracy it gave up. Most of these stops were defects of the rigid step and are fixed rigidly. Where Coulomb friction has no rigid answer (a jam, a free part on two friction faces), the step is solved again with the friction rows regularized, and the run counts it, marks it, shows it and reports the creep it allowed. Of the 32 reported scenes that stopped on 1.23.1, 21 now finish rigid, 7 finish through the fallback (the largest creep 2.25e-7 m) and 4 still stop.

### Added

- A regularized friction fallback. Only when a step's rigid solve and its rescue both fail at the halving's floor is the step solved again from the same start, with every friction row (a joint's, a contact's tangent pair, a law's friction, a coupling's loss) on the smooth law `f = -B v / sqrt(v^2 + v_t^2)`. A capstan's node rows stay rigid.
- If the regularized step fails too, the run stops as before and the message names both attempts (`...; nor does its regularized step (every friction row on the smooth law): its worst row is ...`).
- `v_t` is derived from the run: `v_t = solver.soft_creep / (lever T)` in each row's own units, with T the run's duration. A stuck row then creeps at most `solver.soft_creep` at its farthest point over the run while its load is within 1/sqrt(2) of its bound.
- The limits key `solver.soft_creep`, 1e-6 m.
- The scene field `tendons.settings.strict` (`true` or `false`, default false). With `true` the fallback is not tried and the stop says so. Anything other than a bool is refused by name. A scene that gives the field is written as scene version 18, so 1.23.1 refuses it; scenes without it read and write as before.
- The event `friction_regularized` in events.csv at the first regularized step, naming the row and `v_t`. The viewer reports, marks and selects it as it does `loop_singular`.
- New summary.md lines for regularized steps (their count, `v_t` and the largest creep with its row), for patch re-solves and for loaded points let go at a face's border. stdout's count line gains `, N regularized`, `, N patch re-solves` and `, N let go at a border`.
- The telemetry events `solver.regularized` and `solver.border`, and the counters `regularized`, `patch_splits`, `patch_releases`, `border_splits`, `border_crossings` and `border_floor_releases`.
- The section "Regularized friction" in `docs/model.md`.
- An invariant tester in the full tier (`random_scenes_keep_the_invariants`): 500 generated scenes, seed 20261214, each run at h, h/2, h/4 and under a small load, held to the energy balance, a closed cord's rest length, loss terms that shrink under refinement, events consistent with gaps, and a metamorphic check. All 500 hold. Its cost is bounded by a step budget, `[steps.invariants]` in `tests/budgets.toml`.
- Fifteen ladder cases, one or more for each fixed report.

### Changed

- Each row now reads its tolerance in its own units, `gam_row = h^2 / m_row`, where it used the heaviest coordinate's for every row. A light gear beside a heavy one no longer stalls. This moved 10 of 232 digest entries (4 of 58 golden runs) and 2 of 32 smoke files, and 28 shipped ladder runs.
- A friction row whose rate the other engaged rows already fix takes the force that rate leaves instead of acting as a stick row of its own, so the step no longer takes a least-norm direction or stops where the load moves. Two event values moved with it, `coupling_backlash`'s catch force and `contact_pin_slot`'s re-close normal (`docs/outputs.md` gives the new values).
- Contacts on one body pair with parallel normals and points on one plane (within `solver.stop_past`) are solved as one patch: one normal row at the load's centre, two tilts, one friction pair and a torsional row where the points spread. A member that leaves the plane, or a centre outside the hull, is solved again without it.
- A step that does not converge while carrying a loaded point past its face's border is split at the crossing, and the point is let go there.
- A stop's, contact's or loop's gap row coarser than `newton_tol` is accepted at float64's floor on a step whose Newton stalled, when every other row is under `newton_tol`.
- The design check's WARNs for friction-row stalls (a holding jam, a part on friction faces) now say the run takes the regularized fallback and that `strict` stops it there instead. The WARNs for normal-row stalls (coplanar pads, a handover) say the run can still stop, and no longer fire on what the patch settles.
- Two WARNs are retired because their scenes now run rigid: a pin or slot laid open beside a law, and `loop PINS: friction of ELEMENT` (a loop at a dead point with friction).
- A scene whose rigid step never fails at the floor is computed as before, to the byte.

### Fixed

- A brake's stop on its Coulomb side (#14).
- A lever held three ways (#15).
- Gears at the edges of their bands (#17).
- A pin carried past its ramp's border (#18).
- A pawl driven past the jam angle, through the fallback (#19).
- A pressed head with a drag behind a coupling (#20).
- A free part in a two-face cup, through the fallback (#21).
- A crank-rocker at its dead point (#22).
- Four coplanar pads (#23).
- The pin side of a pin beside a held law (#25), the minimal scenes of a can handed between faces (#29), and the minimal of a self-locking worm's turntable (#10, through the fallback).

### Known limits

- The creep bound holds while a row's load is within 1/sqrt(2) of its bound; nearer the bound the smooth law creeps faster (`v_t s / sqrt(1 - s^2)`). A row at its bound within `newton_tol` is counted as sliding.
- A row's lever reads a body's radius of gyration and its stop faces, not its cord nodes or contact patches.
- The fallback regularizes friction rows only, so a stall in normal rows still stops with both attempts named. #10's full scene (a self-locking worm lowering the load it overhauls), the faces side of #25 and #29's full scene (a cylinder handed between faces of two body pairs) still stop.
- #15's lever-heavy variant ran on 1.23.1 and stops on 1.24.0 at 0.375 s on contact "trip": the touch lands where the stop's row and the trip's normal row are redundant and inconsistent. Moving the dog by 1 um either way runs.
- The energy balance accounts for regularized contact rows only, not a joint's, law's or coupling's friction.
- #19's jam holds on its test case and named variants; whether it holds depends on the phase at which the wheel reaches the knot.
- A patch with a turned member, or a sliding patch, can be much slower: #23's full scene takes 14,961 least-norm directions where it took 106.
- A coarse gap row spends its Newton budget before it is accepted at the floor; #28's full scene takes about seven times as long as on 1.23.1.
- A point within `SPLIT_LEAST` of a step of its border is let go at the step's start, up to `SPLIT_LEAST h |w|` early (3.9e-9 m on #18).
- The viewer shows the fallback's event, not the patch re-solves or the border releases (summary.md and stdout count both).

## 1.23.1 - fixes after the viewer batch (tag `involve-v1.23.1`, 2026-12-13)

A patch release for defects found by a tester who built mechanisms from the docs alone (#10 to #31). No golden byte moved (0 of 232 digest entries, 0 of 32 smoke files), and there is no new scene field, scene version, limits key, protocol change, viewer response or dependency.

### Added

- A stop that does not converge names its worst row by kind and element, its residual, and whether it sat at float64's floor, for example `the step does not converge at h = 3.91e-07 s: its worst row is the contact friction row of contact "latch", residual 0.0198, not at float64's floor (1.2e+15 times it)`.
- Design check WARNs at the lay for configurations the rigid step cannot settle yet, each with a way round:
  - `law NAME: holding jam`, a holding face past the jam angle (90 deg - atan(mu)) with `mu > 0`, replacing the OK note that promised the hold.
  - `contacts A|B: friction faces`, a free body seated on two or more friction guides of a moving part (way round: friction on one face, or the load ramped in).
  - `contacts A|B|C|D: coplanar`, more than three contacts between two bodies on one plane within 1e-6 rad and 1e-6 m (way round: three pads).
  - `contacts A|B: handover`, one patch on two coplanar faces (way round: a 1e-4 rad tilt so the planes cross inside both extents, or both contacts frictionless).
  - `loop PINS: friction of ELEMENT`, a loop laid near a dead point with a friction row on it (way round: 0.25 rad past the dead point, or no friction).
  - A pin laid open beside a law held at gap 0 on its loop, told apart from one a drive's start value opens.
- `docs/model.md` gains "Where the step cannot settle them yet" and the matching limit sentences.

### Changed

- "Parts drawn: as the rule sizes" keeps a body's shape, as it keeps a mesh, and a test now holds it.
- A law counts as open only when its multiplier is at the solver's zero or its gap is past the step's reach. The shipped runs `escapement_strike` (404 events to 12) and `escapement_catch` moved with it.

### Fixed

- `motor_stall` and `motor_current` on a screw compared its travel in m/s against a threshold in rad/s; they now read the turn rate `|k v|`, k = 2 pi / pitch (#11).
- A slope change no larger than 1e-9 of the slopes in a law's table is no longer a knot, so a roundoff knot no longer halts a run (#12).
- `law_open` events were written by the gap alone (#13).
- Springs', dampers' and force laws' ends now count in the step's reach, so the stiff side of #14's scene runs past its old stop (#14).
- A reaction-read `mu` was refused scene-wide; now only an element with bodies both inside and outside the reacting joint's subtree is refused (#16).
- `involve check` now refuses, with exit 65 and run's words, what `run` refuses at the lay: a cable's pretension count, a spring preload that leaves no rest length, a spring or force law with its ends at one point (#24).
- The docs now say a motor's line acts under an angle table and the drive is what the table adds beyond it (#26).
- A contact's push now enters the friction bound of a world slide (across its axis) and of a thread (along the screw), lagged one step; the ladder cases `slide_pressed` and `thread_pushed` hold the answers (#27).
- A dog carried into its lug by a drive is judged at the first stroke pose where its gap closes, so a working clutch is no longer refused (#28).
- The magnet WARN compares with a relative tolerance of 1e-4 of its pull, `free_body` counts force laws, and each says what it does not count (#30).
- The docs items listed in #31, each stated on its page with a test that shows it (#31).

### Known limits

- The named row is the one with the largest residual, and its floor ratio is that row's own, so a stop can say "at float64's floor" while a smaller row is above its floor.
- A contact's push in a joint's friction bound is lagged one step, so a pressed slide slips by the first steps' slip (1.0e-8 m on `slide_pressed`) before it holds. A contact's friction is not counted in the bound, only its normal.
- The stroke-pose judgment keeps the lay's verdict for a dog turning into its lug from behind.
- A law laid with its gap between `GAP_HOLD` and the step's reach reads open at the lay, so a first step that holds it loaded writes a `law_close` for a spell that never opened.
- The new WARNs judge the lay alone: a configuration reached later in the run is not warned, and a warned lay may still run.
- Twelve reported scenes still stop: #10, #14's minimal, #15, #17, #18 and #20 name their row, and #19, #21, #22, #23, #25 and #29 are warned at the lay.

## 1.23.0 - the parts drawn (tag `involve-v1.23.0`, 2026-12-12)

The viewer now draws every part as the scene sizes it, draws a body without a mesh from a box or a cylinder, and draws stops. A scene that gives none of the new fields looks and reads as it did in 1.22.0.

### Added

- Stops are drawn: each face as a block in its body's frame, coloured by its force on the cords' ramp, with a Stops section in Components, a tooltip naming its force, and a mark when a `joint_past_stop` event is chosen.
- `/api/nodes?stops=1` returns each stop as the run names it (`A.fa|B.fb`), its bodies and both faces. Without the parameter the answer is unchanged.
- Optional display fields, read by no solver, check or output: `face_width`, `teeth_a`, `teeth_b` and `color` on `tendons.couplings[]`; `width` and `color` on a `wrap` node; `length` and `color` on a `drum` node; `diameter` on `tendons.pins[]`, `tendons.slots[]` and a screw's `tendons.joints[]` entry; `depth` and `color` on `scenario.stops[]`; `size` and `color` on `tendons.forces[]`; `width` on every `tendons.cables[]` entry (so a flat belt draws as a band); `color` on `scenario.contacts[]`.
- A body's `shape`: a `box` with `size` [x, y, z] or a `cylinder` with `radius` and `length` along z, optionally with an `offset`. It is drawn where the body has no mesh, in the body's `color`, and can be picked, sectioned and framed like a mesh. Mass and inertia stay the body's given numbers.
- `pitch_radius_a` and `pitch_radius_b` may now stand beside a typed `ratio`. The ratio drives the solver and the radii are drawn.
- `display=1` on `/api/run` and `/api/nodes` returns the display fields (null where not given), bounded and refused by name. The app retries without it against an older server.
- Bounds `DISPLAY_LENGTH` (1e-6 to 1000 m, every display length) and `TEETH` (1 to 10000), with limits keys `scene_bounds.DISPLAY_LENGTH` and `scene_bounds.TEETH`.
- Design check WARNs (`DISPLAY_FIT` = 0.005): `coupling N: teeth` (teeth against the ratio), `coupling N: module` (two gears whose modules differ), `coupling N: pitch radii` (radii against the ratio), `screw N: diameter` (thread diameter at or under twice its `radius`), `pin N: diameter` (a loop pin against the joint pin it is), and `body NAME: shape` (inertia more than `SHAPE_INERTIA_FACTOR` = 2 times off the shape's solid, either way).
- Components panel: a per-row colour override for the session (never written to the scene or sent), and a Settings choice "Parts drawn: as the scene says / as the rule sizes".
- The selection read-out hint now covers nine kinds, adding the contact, runner, screw and joint spring.
- Example `docs/examples/23-shapes` (a car and a counterweight over a sheave from shapes alone), shipped as `examples/shapes.iscene`, with the recipe "A mechanism from shapes alone" in `docs/building-scenes.md`.

### Changed

- A scene that gives a display field or a `shape` is written as scene format version 17. Every other scene is written byte for byte as before.
- Couplings draw as two gears at their pitch radii, with trapezoid teeth where a count is given. Sheaves, drums, pins, slots, threads, stop blocks, force-law glyphs and contact marks follow their fields where given.
- No golden output moved (0 of 232 files). The shipped examples moved by their version stamp alone.

### Fixed

- A small body covered by its own stops can be picked again: a stop block is picked only on its drawn edges.
- `docs/examples/13-sheath-core` now opens at one home-view framing (a race with the events line had made it open at one of two).

### Known limits

- A stop outside the home view's box can start off-screen.
- A stop's `depth` sizes face a's block only. A face name shared by several face guides of one body is drawn as the first.
- Teeth are trapezoids, not involutes. On crossed axes (a worm, a bevel) no teeth are drawn and the module and pitch-radii WARNs are not judged.
- A drum's barrel of a given `length` is never widened. A sheave or drum on a body with a mesh is not drawn.
- A pin, a slot and a screw have no `color`. The width control does not widen gear outlines, slot walls or a screw's helix.
- `DISPLAY_FIT` catches a one-tooth error only on a gear of under 200 teeth.
- The shape WARN is judged only where `mass` and `inertia` are both given, and warns real parts whose mass sits at the corners or near the centre. A cylinder is drawn as a 48-gon.
- A band is picked on its centre line, not across its drawn width. The joint spring's coil is drawn as a line.
- A screw's helix length is the viewer's rule (no field gives its travel).
- `sphere` is not yet a shape.
- A server before 1.23.0 ignores `display=1`, so parts are drawn by the rule.

## 1.22.0 - one file out of every run (tag `involve-v1.22.0`, 2026-12-11)

Every run now leaves one `.isim` file you can open, send or rerun, `involve export` writes a run's numbers as CSV without NumPy, and `involve pack` reports the design check (#3).

### Added

- `involve run SCENE --out DIR` also writes `DIR/NAME.isim` (NAME as `pack` names the scene) as its last write. `involve unpack` gives back the folder's four files byte for byte. `--no-pack` writes the four files alone.
- `involve export RUN [--table NAME] [--columns a,b] [--frames F..T] -o x.csv` writes a table of a run (an `.isim` or a run folder) as CSV in the viewer's export format. `-o -` writes to stdout. Refusals exit 64 (unknown table or column, frames outside the run), 65 (a refused run's record or an `.iscene`) or 74 (a path not there).
- Limits keys `export.cells_most` (134217728) and `export.read_most`, in `involve limits` and `docs/limits.md`.
- `involve pack --run DIR` packs a run folder that is not beside the scene. `pack --design` and `pack --no-check` (below).
- A `wrap_angle` WARN in `involve check` for a cord that goes round the far side of a wrap, with the fix (the sign of the wrap's axis). Its margin is `design.wrap_side_margin`, one degree. It is judged at every pose and reported once at its worst.
- A fuzz target `export_args`.

### Changed

- `involve run x.iscene --duration D` now records D as `scenario.duration` in the `.isim`, so rerunning the `.isim` gives the same run. The checks judge the scene as run. `--design`, `--no-check`, the caps and `--jobs` are not recorded.
- `involve pack` runs the start checks and the design check and prints `check`'s lines on stderr. A start-check event refuses the pack (exit 2, no file); `--no-check` packs anyway, since a packed scene is also how a fault is reported. A design REFUSE refuses the pack only under `--design` or `"design_check": true`.
- The packing of a run's own `.isim` is atomic (`NAME.isim.part` then a rename). `--force` replaces it and names any other `.isim` left in DIR. A manifest name that is not a plain file name is refused (65) before anything is written.
- The `.isim` a run writes stores its npz members uncompressed, which cut the pack's share of a run's instructions to 15.87 % (`r4_stroke`) and 12.21 % (`mk2_cycle`). The shipped `.isim` files moved for this; their arrays did not.
- The manual, `docs/building-scenes.md` and `docs/cli.md` teach one workflow: `pack`, `run x.iscene`, `view x.isim`, `export`. Loose folders remain the authoring form.
- `docs/building-scenes.md` explains that a motor-only joint is held at rest for the stroke check and how to give the stroke, and states that a tendon scene with no cable is refused (exit 65).
- No golden output moved (0 of 232 files).

### Fixed

- `run --duration` was not recorded in the `.isim`, so rerunning it ran the scene's own duration.
- `involve check` printed no warning for a cord drawn round the wrong side of a wrap.

### Known limits

- `involve pack` deflates every member, so `pack --run DIR` and a run's own `.isim` unpack to the same bytes but are different files.
- The pack still costs about an eighth to a sixth of a run's instructions, nearly all of it deflating the meshes.
- `--design` and `--no-check` are not recorded in the `.isim`. `--duration` is the only override a run records.
- A wrong side is not reported where the neighbours fold the cord within half of `design.wrap_side_margin` of straight back.
- `pack` builds no tendon model and prints no near-miss note for a misspelt key.
- `export` reads a table whole even when `--frames` narrows it, its time column is always seconds, a column name with a comma cannot be given to `--columns`, and `export RUN -o - | head -1` exits 74.
- `--force --no-pack` leaves an earlier killed pack's `NAME.isim.part` unnamed. `pack --run DIR` does not check that DIR is a run of the scene.
- The viewer lists a run folder that holds its `.isim` twice.

## 1.21.1 - the outputs held to hand predictions (tag `involve-v1.21.1`, 2026-12-10)

A patch release fixing what runs wrote against hand predictions. It adds no capability, field, parameter or endpoint, and no golden output moved (0 of 232 files).

### Added

- Ladder cases `belt_hold_slip`, `drive_drag`, `coupling_catch_loss` and `fourbar_drag`, shipped under `examples/ladders/` with their runs.

### Changed

- The shipped runs `belt_slip.isim` and `belt_tensioner.isim` moved (their `s`, rest lengths and tensions after slip onset), and `winch_stall`'s scene and run moved for its new `pitch`.

### Fixed

- The event list no longer writes `contact_close` and `contact_open` pairs at the solver's zero force. A contact now closes only above a tolerance derived from `newton_tol`.
- A joint's friction on a coordinate given by a drive was dropped. It now slips at the drive's rate, so `drive` carries it and the energy's `in` and `slide` hold its work (a table-driven lead screw keeps its thread friction).
- A lossy coupling booked the catch's impulse energy as `coupling_loss` when its teeth met across the backlash band. It now books only the mesh's slip work.
- A closed belt slipping on a pulley lost its grip over time as its spans traded rest length. Rest lengths now move once at slip onset and then hold, and the ratio stays at the capstan bound.
- A driven four-bar with friction at a pivot wrote `loop_singular` and stopped at the first rate reversal. Friction whose rate a pin loop fixes now slips at that rate's sign.
- A flipped stop normal is refused by the stop's own message (`the faces do not face each other (normals not opposed)`) instead of `guide_off_mesh`.
- The `winch_stall` example is wound at the cord's diameter and passes `check --design`. Its stall answer is unchanged.
- `docs/model.md` states a drum's static tension and how the design check judges a free part's landing.

### Known limits

- A contact close whose normal force is at or under `newton_tol` (1e-8 N by default) writes no event.
- A given coordinate at a rate of exactly 0 (a no-back's hold) has no friction.
- A catch on a halved or split step still books a small jump in `coupling_loss`.
- A lossy coupling without backlash downstream of a catch does not converge.
- An open cord slipping on a pulley that turns under it still drains the segment ahead of its wrap, and the run stops by name when the segment runs out.
- A belt's rezone is lumped: a frame shows the marker one step's sweep on. Steady slip is exact.
- `belt_hold_slip`'s energy walk is a finding: its motor start is not first order in its first step.
- A joint whose share of a loop's free motion is under the loop set's bound is taken as determined and slips rather than sticks. No shipped scene has one.
- Two flipped stop faces are still opposed, so such a scene is refused by `guide_off_mesh`.

## 1.21.0 - a strike held, a plot whole, the weekly run (tag `involve-v1.21.0`, 2026-12-09)

A fixes release with no new capability, scene field, parameter or endpoint. A ratchet or escapement wheel no longer slips through a pallet that is still coming down, and the viewer's plot waits for all its data.

### Changed

- A one-sided law's step over one crest of its table is now halved instead of committed when the follower is still below the crest and moving into the face it started on. This is a time-of-impact test on the line the step started on; the step is halved rather than advanced to the impact.
- If the halvings reach their floor, the run stops by name: `law "<name>"'s q_a passes a crest of its table with the follower below it in one step at h = ...`. A pass over two or more pieces of a table is handled as before.
- No golden byte moved (`regen-golden` printed 0 of 232 files and 0 of 32 smoke files). Every scene reads and writes as 1.20.0 wrote it, and the 150 frozen viewer responses hold.
- Of the shipped law runs, only `ratchet_hold` moved, its slip wheel ending at -2P to 7.3e-13 (4.0e-13 before) with the same forces and events.
- The ladder's `RED` list has a third outcome. A case that runs, reads its output and misses the one quantity its row names is held red and printed with its value. `CONTRIBUTING.md` names the three outcomes.

### Fixed

- A motor-driven escapement wheel under a one-sided law could pass through the face its pallet had already lowered onto and end a half turn wrong (-pi where the answer is -pi/2), with no `law_past` event to say so. The new ladder case `tests/ladders/escapement_strike/` holds the right answer to the bit at steps from 1e-4 s down to 1e-5 s. The "follower given by a drive must be at its seat" limit is gone from `docs/model.md`.
- The viewer's frames store treated a failed request for a chunk's turns (a 503 from a busy `involve serve`, or no answer) as loaded, so a plotted series such as a stop's force could stay `null` for hundreds of frames while the store reported itself complete. Such a chunk is now asked again, and the store is not complete until its turns arrive. A refusal (422) is still kept as an error.
- Every joint kind's mark and a screw's pitch line are drawn in a colour chosen against their own body's colour (`jointMarkColours` in `ui/src/theme.ts`), so a gimbal's cross no longer disappears over a body of a similar colour in the dark theme.
- The viewer's ruler offers a closed cord's points once; its repeated last point is no longer a second candidate.
- The `belt` design check names the missing friction at a binding pulley with `mu` 0, and gives "laid slack" only when the rest tension is 0.

### Known limits

- A seated follower on a steep face at a very small step can stop the run. The escapement stops at h = 1e-6 s with "the step does not converge", by name, because the face's line resolves the coordinate more coarsely than Newton's tolerance there. The scene runs from 1e-4 s down to 1e-5 s.
- The one-crest rule holds while the step's reach divided by 2^8 is less than the face's width above the follower. Past that the run stops naming the law and the crest.
- While a wheel sits on a face, its run writes `law_open` and `law_close` events in pairs every few steps. The answer is right.
- A server that stays busy keeps a chunk's turns being asked again and the store not complete, as for any frames chunk.

## 1.20.0 - force laws (tag `involve-v1.20.0`, 2026-12-08)

Force laws: a magnet that holds a lid, a damper that slows it, a bumper that catches it. Until this release the only force laid between two points of two bodies was a spring's.

### Added

- `tendons.forces[]`, each entry a force along the line between `point_a` on `body_a` and `point_b` on `body_b` (the world when `body_b` is left out), with a unique `name` and a `kind`.
- Kind `magnet`: a pull of `F0 (g0 / (g0 + g))^2` given by `F0` and `g0`, or a `table` of [gap, force] rows that starts at gap 0, has strictly increasing gaps and non-rising forces, and ends at force 0. `F0` is the pull with the points together and `g0` the gap at which it falls to a quarter. Its potential is booked in `elastic`.
- Kind `damper`: a force of `damping` times the rate of length change, its work booked in `damp`.
- Kind `bumper`: the spring's law (`stiffness`, `damping` defaulting to 0, and `rest_length` or `preload`), acting only while compressed and clamped so it never pulls.
- A scene with `forces` (an empty list included) is written as format version 16. 1.19.0 refuses such a scene by its key.
- Three bounds in `validate::LIMITS`: `MAGNET_FORCE` (0 to 1e5 N), `MAGNET_GAP` (1e-6 to 1 m) and `FORCE_TABLE_ROWS` (2 to 1024).
- `tendon.npz` gains `force_law_force` (N, positive a pull, a bumper's push negative), `force_law_length` (m) and `meta.forces` naming each law's `name` and `kind`. They are written only on a run with a force law.
- Two events: `magnet_release`, when a magnet's pull falls under `MAGNET_RELEASE_SHARE` (0.5) of its `F0` (or its table's first force), and `bumper_strike`, when a bumper closes past its free length, with the closing speed.
- The design check judges force laws in the `spring` class, region `force <name>`. It warns on a magnet too weak to hold the load along its line at rest, and refuses (exit 65) a bumper laid compressed without a preload, giving the preload that lays it. Its finite-difference step is the `involve limits` key `design.force_fd_step` (1e-6).
- `/api/nodes?forces=1` gives each law's ends, kind, parameters and (with `looks=1`) its kind's colour. `/api/turns?forces=1` gives each law's force and length a frame, capped at `TURNS_VALUES_MAX`. Both are in `ui/PROTOCOL.md`.
- The viewer draws each law between its points: a magnet as two faces its gap apart, a damper as a dashpot, a bumper as a pad that bulges as it is pressed. Each can be hovered, shown or hidden from a Force laws section in Components, selected, plotted and exported, with its events marked at the glyph.
- The ladder cases `magnet_latch`, `damper_terminal` and `bumper_settle` now run, and every row of `docs/mechanisms.md` reads "runs".
- `docs/examples/22-lid/`: a printed lid on a hinge with a torsion spring, closing against an air damper onto a rubber pad, held by a magnet until a finger's pull opens it. `docs/model.md` has a "Force laws" section and `building-scenes.md` the recipe.

### Changed

- A force law is refused by name at the lay (exit 65) when its two ends are at one point, or when a bumper's `rest_length` is longer than its laid length without a `preload`. A length reaching zero or a line reversing during a run stops it naming the law.
- Force laws enter every reader of a two-point force: a slide's friction bound, a thread's axial force, a hinge's thrust bearing and the joint reactions.
- No golden byte moved (0 of 232 files, 0 of 32 smoke files). A scene with no force law is read, written and run as 1.19.0 did, and the 150 frozen viewer responses hold.

### Known limits

- Each law acts along the line between its two points. A magnet has no orientation or torque, and two magnets side by side pull as two points.
- Only the magnet takes a table. A damper is linear and a bumper linear in stiffness and damping.
- A bumper's damping switches on in the step it closes, so its force jumps by `c v` at the strike and the step does not split there. A hard, fast strike can put the energy balance past its bound at that step.
- A bumper has no contact geometry. A strike hard enough to close it to zero length stops the run.
- A magnet seated farther than `g0 (sqrt 2 - 1)` (0.414 `g0`) pulls under half its `F0` at rest, so `magnet_release` never arms for it.
- The magnet's potential is concave, so backward Euler gains a little energy a step on it (first order), and a runaway past the release grows faster in the step than in time. `magnet_latch` uses a step of 0.125 ms for this reason.

## 1.19.0 - joints of more than one coordinate (tag `involve-v1.19.0`, 2026-12-08)

Joints of more than one coordinate: a ball socket, a shaft that turns and slides, a gimbal, and a part that is simply free. Until this release every body in the tendon mode had one coordinate.

### Added

- `bodies[].kind` gains `ball` (three coordinates, field `point`), `cylindrical` (two, `axis`) and `universal` (two, `point`, `axis_a`, `axis_b`), and the tendon mode now reads `free` (six). The fields are world quantities at the scene's pose, moving with the parent.
- A drive's `on` names its coordinate on a joint of two: `turn` or `travel` on a cylindrical, `a` or `b` on a universal.
- A scene with any of these kinds is written as format version 15. Every earlier scene reads and writes byte-identical.
- A ball's turn is a rotation vector stepped multiplicatively, so no pose is singular and there is no gimbal lock. A free body's travel is its centre of mass's.
- A ball takes `tendons.joints[].damping` on its turn.
- Friction on the new joints reads the joint's reaction of the last accepted step, one row a coordinate, with `pin_radius` as the moment arm. A ball has three rows, a cylindrical a slide's row and a hinge's, a universal a hinge's row on each axis. `meta.friction` names such a row `body:coordinate|`.
- `tendon.npz` gives a body of n coordinates n adjacent columns of `q`, `v` and `drive`, named by `meta.coords` (`B:rx`, `B:ry`, `B:rz` for a ball). `meta.coords` is written only on a run with such a body.
- The design check's class `free_body` warns on a tendon-mode free body that no cord, spring, stop, contact, pin or slot reaches.
- `/api/run` gives such a body a `joint` field, and `/api/turns?coords=1` gives each body's `q` and `v` a frame. Both are in `ui/PROTOCOL.md`.
- The viewer draws a ball as its socket, a universal as its cross and a cylindrical as a rail and a ring, each hovered and read out with its coordinates, rates and drive, plotted and exported. A drive on one coordinate is keyed by that coordinate.
- The ladder cases `conical_pendulum`, `gimbal`, `dropped_part`, `free_drop` and `spun_shaft` run.
- `docs/examples/21-gimbal/`: a camera held level on a two-axis gimbal while the deck under it rolls and pitches. `docs/model.md`, `docs/outputs.md` and `building-scenes.md` describe the new joints.

### Changed

- Refused by name, each at its field: a missing `point` or axis, a universal's axes not square to each other, a missing or misplaced `on`, a drive on a ball, a drive on a free body in the tendon mode, a missing `mass` or `inertia`, a free body with a `parent`, and the new kinds in a scene with no `tendons`.
- No golden byte moved (0 of 232 files, 0 of 32 smoke files). A scene with no such joint is read, written and run as 1.18.0 did, the particle solver's `free` body reads as before, and the 150 frozen viewer responses hold.
- `README.md`'s table of design check classes lists every class.

### Known limits

- No planar joint, and no screw with a second coordinate.
- A free body meets only the stops and contacts its scene declares. Its initial angular velocity cannot be written, and `free_body` counts a cord tied to the part but slack at rest as holding it.
- A ball's friction is a box of three rows, so turning about an axis between them it can resist up to sqrt(3) times a disc's bound, and a shaft that turns and slides at once up to sqrt(2) times one Coulomb bound. A universal's bound reads its reaction force only.
- A steady turn is reached at first order. The conical pendulum's cone lags by -2.726e-3 rad at h = 5e-4 s, halving with h.
- A ball's and a free body's output `q` flips sense when the turn passes pi; the pose stays continuous. The viewer labels their turn rates "rate", but they are the angular velocity.
- Joint springs, couplings, laws, motors, pins and slots in a chain with one (a spatial loop), twisted segments and runners on or under one are refused by name on these joints. A joint's `damping` is a ball's only.
- A stop or contact on a turning body takes a first-order Newton direction in its turn columns.
- A universal's carried section plane follows the body's whole pose, so a turn of `b` tilts it.

## 1.18.0 - the belt (tag `involve-v1.18.0`, 2026-12-07)

A belt between two or more pulleys now runs: it drives, it stretches, and past its grip it slips. A belt is a closed cord, so it reuses the cord's stretch, its `wrap` on a hinged body and the capstan law for slip.

### Added

- `tendons.cables[].closed` (boolean, false when left out) closes a cord's route, the last node joining the first. A closed cord has no `end`, every node is an inner node, and its rest length is laid from `pretension` or `slack` as an open cord's.
- A node's `teeth` (boolean, on a `wrap` only) makes a toothed wrap that holds whatever the tension ratio, as a timing belt's pulley does.
- A scene with either field is written as format version 14. Refused by name (exit 65): a closed cord with an `end`, a `drum` or `runner` node, fewer than two nodes, neither `pretension` nor `slack` (the message names `"slack": 0`), a node's `twist` or `bears_on`, or named by another cord's `bears_on`; `teeth` on an end, a via or a drum.
- At the lay, a wrap whose axis is not parallel to the first wrap's (within `solver.belt_parallel`, 1e-6 rad) and a route whose spans cross (a twisted or crossed belt) are refused by name.
- A wrap on a hinged pulley turns it by `(T_out - T_in) R`. Each node holds while the tension ratio is within `e^(mu theta)` and slides at that bound otherwise. Slip work is booked as `node` in the energy record.
- `tendon.npz`'s meta names closed cords under `closed`, and `trajectory.npz` marks each with `closed: true`, its points closing the loop. Each side's tension is its segment's, and the slip's length is the existing `slide` column.
- The event `route_slip` (with `node`, `ratio`, `bound` and `slide`), raised once a spell at a closed cord's node that slides. It is never raised on an open cord, a toothed node or a frictionless node.
- The design check's `belt` class holds a closed cord's grip at rest against its motor's stall torque (or `torque_limit`): REFUSE past the capstan limit, WARN past it over the cord's `safety_factor`. A loop the check does not cover (a via or drum on it, two motors, a pulley on a moving centre) is named in the notes.
- `/api/nodes` gives `closed: true` on a closed cord and `teeth: true` on a toothed wrap, and `/api/run` gives `closed: true` on a closed cord's cable. The viewer draws a belt as a closed cable with no end knot, `route_slip`'s dot at its pulley and ridges on a toothed wrap; its tensions are plotted and exported.
- Ladder cases `belt_ratio`, `belt_slip` and `belt_tensioner`, and the example `docs/examples/20-belt/` (a turntable driven through a round belt with a sprung idler, loaded until the belt slips).

### Changed

- No golden byte moved ("moved against the previous outputs: 0 of 232 files"). A scene without a closed cord or a toothed wrap is read, written and run as 1.17.0 did, and an open cord's outputs and viewer answers are unchanged.

### Known limits

- No creep. A held wrap is a point of its pulley, so at steady tensions the speed ratio is r1 / r2 exactly.
- No groove factor. The grip is the flat capstan law `e^(mu theta)`; for a V-belt or a round belt in a groove, give the effective `mu`.
- No belt mass, so no centrifugal tension and no span vibration across the belt.
- Parallel pulleys only. A twisted, quarter-turn or crossed belt is refused by name. A loop of vias alone has no common axis and its crossing is not judged.
- No tooth skipping. A toothed wrap holds whatever the load, and the viewer's ridges do not show the pulley's tooth count.
- A belt can slip by about its shorter segment's rest length over a run; past that the run stops with `RanOut` at the segment.
- The `belt` check is the quasi-static capstan limit at rest. `route_slip` is judged at the output frames, so a spell shorter than one frame is not seen.

## 1.17.0 - joint reactions (tag `involve-v1.17.0`, 2026-12-06)

Involve now reports what each joint's pin carries and checks whether it will hold. Friction on a joint inside a chain, refused before, takes its normal force from that reaction, so an arm with a stiff elbow runs.

### Added

- `tendon.npz` gains `reaction_force` and `reaction_moment` (frames x bodies x 3, world vectors, the moment about each joint's point), named by `meta.reactions`. They are written only for a run with a chained body or a pin. `meta.reaction_omits` names elements whose part across a joint is not in the reaction (a coupling, a law, a runner, a twisted segment's torque, a friction against a body other than the parent).
- `tendons.joints[]` gains `pin_radius` (a hinge's friction radius against the pin's radial load) and `pin` (`radius`, `material`, `break_load`, `safety_factor`, on a hinge or a slide). A scene with either is written as format version 13.
- Refused by name (exit 65): a radius at or below 0, a `break_load` at or below 0, a `safety_factor` below 1, any of them past its range, a pin on a body with no joint or on a screw, a `pin_radius` on a body that is not a hinge, the two radii unequal, an unlisted field of the pin.
- A `mu` on a chained joint, or on a world hinge with a pin radius, now reads the joint's reaction from the last accepted step. A hinge's bound is `drag + mu (pin_radius |R_radial| + radius |R_axial|)` and a slide's `drag + mu |R_perp|`. The lag's feedback is bounded by `solver.pin_lag_gain` (0.5).
- The design check's `pin_load` class holds each pin's quasi-static load at rest and along the stroke to `break_load / safety_factor`: REFUSE past it, WARN past `design.pin_load_share` (0.5) of it. Its adjustment is the `break_load` that clears it.
- `/api/turns?reactions=1` adds a `reactions` field with each body's joint reaction a frame. The viewer names a body's joint reaction in its hover, and plots and exports `reaction_force` and `reaction_moment` per body.
- Ladder cases `chain_reactions`, `world_reactions`, `chain_pendulum` and `pin_friction`, and the example `docs/examples/19-arm/` (a two-link printed arm with friction at both pins and an undersized-pin variant the check refuses).

### Changed

- No golden byte moved ("moved against the previous outputs: 0 of 232 files"). A scene with neither a chain nor a pin is read, written and run as 1.16.0 did, and its `tendon.npz` keeps every byte.
- `involve check` refuses a reaction-read `mu` the model refuses, with exit 65 and the same words as `involve run`.

### Known limits

- `pin_load` is quasi-static. It counts weights, loads and springs at each pose and the cords' laid pretension at rest, and leaves out cords along the stroke, stops, contacts, laws, couplings, joint friction and inertia. The dynamic peak is the run's `reaction_force`.
- No event is raised for a pin past its limit during a run.
- Friction on a pin is Coulomb only. Rolling bearings and lubricated films are not modelled.
- The friction reads the last accepted step's reaction, a first-order lag.
- Still refused by name: a reaction-read `mu` on a model whose reactions omit an element; a hinge whose lag gain reaches `solver.pin_lag_gain` (a joint held near level by pin friction alone, with the carried centre beyond the radius of gyration; give it a `drag` or a motor's stall); a hinge's `mu` with neither radius; a joint entry naming another parent; a slide on a chained body; a screw in a chain.
- The reaction's inertia comes from backward Euler's momentum difference and is first order.
- Forces not resolved at a point (a gear mesh's force across its axis, a law, a runner, a twist's torque) appear in a reaction only along the joint's free direction.
- Stress in bodies is not computed; the check judges the pin.

## 1.16.0 - laws between joints (tag `involve-v1.16.0`, 2026-12-06)

A law takes a cam or a ratchet as the table a maker designs it from: a one-sided relation `q_b >= f(q_a)` (or `<=`) between two bodies' joint coordinates. Followers lift off and land, pawls ride over teeth and click, and the holding force is never negative. Cams, ratchets, escapement-like catches and wedges run without meshing their geometry.

### Added

- `tendons.laws[]` with `name`, `body_a`, `body_b`, `profile` (rows of `[q_a, f]`, q_a strictly increasing), `sense` (`">="` or `"<="`), optional `period`, `interp` (`"linear"` by default, or `"spline"`, natural without a period and periodic with one), optional `point` on body_b and optional `mu` (else the friction table's). A scene with a law is written as format version 12.
- Refused by name (exit 65): fewer than two rows, q_a not strictly increasing, a period that is not the table's span, a periodic table that does not close, a fixed or screw body, the two bodies one, both coordinates given by drives, a `mu` without a `point`, an unknown sense or interp, a duplicate name, an unlisted field. A table has 2 to 1024 rows.
- A periodic table's q_a is wrapped with extended precision, so a wheel turned many times reads its tooth as finely as on its first turn. A step that crosses a crest is split there.
- Friction where a law has a `point` and a `mu`, acting along the profile with the bound `mu kappa lam` (kappa from the pressure angle). Its work is booked in `slide`.
- `tendon.npz` gains `law_force`, `law_reaction`, `law_gap`, `law_opens`, `law_closes` and, with friction, `law_friction`, named by `meta.laws`, written only for a run with a law.
- Events `law_open` and `law_close` at the step's time (a close names its tooth on a periodic law), and `law_past` below `-stop_past`. Lift-offs and landings are counted at each step, so a click between frames is not missed.
- The design check's `law` class: REFUSE a face the drive pushes at or past the jam angle `90 deg - atan(mu)`, REFUSE a law past at rest, WARN a lift-off along the stroke (its adjustment the lowest lift-off speed), WARN a spline's overshoot past its rows.
- `/api/nodes?laws=1` and `/api/turns?laws=1`. The viewer draws a law's profile on body_a, turning with a hinge or travelling with a slide, with the follower's point marked and coloured by its force; a Laws section after Contacts; `law_force`, `law_gap` and `law_friction` plotted and exported.
- Ladder cases `cam_lift`, `cam_liftoff`, `ratchet_hold`, `ratchet_clicks`, `law_wedge` and their siblings including `escapement_catch`, and the example `docs/examples/18-cam/` (a motor's cam lifting a spring-returned follower, with a ratchet holding it when the duty drops to zero).

### Changed

- No golden byte moved ("moved against the previous outputs: 0 of 232 files"). A scene without a law is read, written and run as 1.15.0 did.

### Known limits

- A law is one-sided. A grooved cam or a desmodromic follower is two laws, one of each `sense`.
- A law reads two bodies' joint coordinates, each body on one joint (a hinge, a driven hinge or a slide), not both given by a drive.
- Friction, the pressure angle and the drawing take the contact at the single `point`. A roller's radius must be folded into the table.
- The cam's geometry is not built from its table, and part meshes are not met.
- A linear table has corners (its f'' is zero between rows), so read a lift-off speed from a spline. A natural spline's end slope is not zero, so a cam started at its first row gives the follower a velocity step at t = 0.
- No restitution: a landing takes the follower's speed into the table.
- A driven follower must be seated before the wheel reaches the next face; a pallet still part-way down can let the wheel through a tooth or more with no `law_past`.
- The friction has one tangent along the profile; none acts across it.

## 1.15.0 - contact (tag `involve-v1.15.0`, 2026-12-06)

Parts that touch now push and rub: a latch, a detent, a snap-fit, a pin in its slot. A contact is a declared pair of patches on two bodies, its normal force one-sided as a stop's and its friction Coulomb.

### Added

- `scenario.contacts[]` with `name`, `body_a`, `guide_a` (a face's `point`, a `cylinder` or an `edge`), `body_b`, `guide_b` (a `face` or a `bore`) and optional `mu` (else the friction table's, else 0). Four pairs are supported: point to plane, cylinder to plane, pin in bore, edge to plane. A scene with a contact is written as format version 11.
- Refused by name (exit 65): a duplicate name, a body not in the scene, the two bodies one, a guide missing or not on its body, a guide of the wrong kind or a pair not among the four, a bore not a full turn, a pin and bore not parallel at the scene's pose, a clearance not over `CLEARANCE`, a `mu` past its range or null, an unlisted field. The model also refuses a pin in a bore whose joints would tilt it.
- The gap, normal and contact point are found in closed form at every Newton evaluation. Friction is two box rows in a tangent frame fixed in body a, and its work is booked in `slide`. A point on a face with `mu` 0 runs exactly as a stop.
- `tendon.npz` gains `contact_normal`, `contact_gap`, `contact_friction` and `contact_point` (the last two world vectors), named by `meta.contacts`, written only for a run with a contact.
- Events `contact_close` and `contact_open` once a spell, and `contact_past` below `-stop_past`.
- The design check's `stop` class covers contacts: REFUSE a pair past at rest, driven past, or whose patches do not meet where the gap closes; WARN a pair that cannot close, one the stroke never closes, and a line contact a joint tilts.
- `contacts=1` on `/api/nodes` and `/api/turns`. The viewer marks a contact at its point each frame it carries load, sized by the force; hover, a Contacts section after Pins, read-out and comparison as a stop's; `contact_normal`, friction size and `contact_gap` plotted and exported.
- Ladder cases `contact_lever_hold`, `contact_lever_drag`, `contact_pin_slot`, `contact_journal`, `contact_latch`, `contact_detent` and `contact_snap`, and the example `docs/examples/17-latch/` (a spring-held hook on a lid's edge, released by a gearmotor).

### Changed

- No golden byte moved ("moved against the previous outputs: 0 of 232 files"). A scene without a contact is read, written and run as 1.14.0 did, and stops are unchanged.

### Known limits

- Box friction: the two rows are fixed in body a's frame, so a diagonal slip can carry up to sqrt(2) mu lam.
- A line contact is borne at its overlap's middle point; the design check WARNs where a joint tilts one.
- Contacts only between bodies on single-axis joints or chains of them. Bores are full turns parallel to their pins.
- No restitution.
- No mesh contact. Only the four declared pairs touch; a face on a face is two points on a face.
- A cylinder or edge given over part of a turn must not cross a face's border while its nearest point lies outside its range; Newton halves to its floor there instead of refusing by name.
- Events are judged at the output frames, and a touch with no load raises no `contact_close`.
- The reader does not refuse a contact already past at the scene's pose. The design check REFUSEs it, and `involve run` without the check pushes the body out in its first step and writes `contact_past`.
- The design check judges a pair a hinge closes at rest only.
- Friction is plotted and exported as its vector's size; the direction is in `tendon.npz`.

## 1.14.0 - the screw and the joint spring (tag `involve-v1.14.0`, 2026-12-05)

A lead screw that lifts and holds, and a spring on a joint's own coordinate (a torsion spring on a lid, a living hinge). The screw's self-locking follows from its thread friction with no flag.

### Added

- `bodies[].kind` `screw` with `pitch` (m a turn) and `hand` (`right` or `left`). Its coordinate is its travel, the turn `2 pi q / pitch` following it.
- A screw's `tendons.joints[]` entry takes `mu`, `radius` (the thread's mean radius, required with `mu`), `drag` and `flank_angle` (the effective coefficient is `mu / cos(flank_angle)`).
- The thread is a friction row on the travel. Raising a load W takes `W r tan(lambda + phi)`, lowering `W r tan(phi - lambda)`, and the thread self-locks when the lead angle is at or under the friction angle.
- A motor on a screw turns it; `motor_torque` reads N m and the `drive` series the force on the travel in N.
- A joint spring: a `tendons.springs[]` entry naming `joint`, with `stiffness`, `damping`, `preload` or `rest`, and `max_deflection`. Its moment is `k (q - q0) + c dq/dt`, in N m on a hinge and N on a slide or a screw.
- A scene with a screw or a joint spring is written as format version 10. Refused by name (exit 65): a pitch missing or not positive, a bad or missing hand, pitch or hand on another kind, a screw's `mu` without `radius`, `flank_angle` on another kind, a coupling on a screw; a `joint` naming no body or a fixed or free one, `joint` beside point-spring fields, `preload` and `rest` together, a stiffness below zero (or zero with no damping), `preload` or `rest` on a pure damper, `max_deflection` not over zero, and an unlisted field. `SCREW_PITCH` is 1e-5 to 1 m and `FLANK_ANGLE` 0 to 1 rad.
- `tendon.npz` gains `screw_turn` and `screw_torque` (named by `meta.screws`) and `joint_spring_moment` and `joint_spring_q` (named by `meta.joint_springs`), each written only for a run that has one.
- The event `spring_travel` when a joint spring passes its `max_deflection`.
- The design check's `screw` class: notes a self-locking thread's angles and raising efficiency where a drive turns it, and WARNs where none does. The `spring` class judges a joint spring's travel at rest and along the stroke.
- `screws=1` and `joint_springs=1` on `/api/nodes` and `/api/turns`. The viewer draws a screw as a helix of its pitch with a spoke and a joint spring as a coil coloured by its moment; both are hovered, read out, plotted and exported.
- Ladder cases `screw_lift`, `screw_lock`, `torsion_lid`, `living_hinge` and `torsion_swing`, and the example `docs/examples/16-lead-screw/` (a gearmotor lifting and holding a platform, a lid on a torsion spring, and an 8 mm lead variant that no longer holds).

### Changed

- No golden byte moved ("moved against the previous outputs: 0 of 232 files"). A scene without a screw or a joint spring is read, written and run as 1.13.0 did.

### Known limits

- The thread is its pitch, mean radius and effective coefficient only; there is no collar friction.
- Joint springs are linear. `max_deflection` is judged by the design check and `spring_travel` and is not enforced. The model takes the given `stiffness` and computes none from a web.
- A screw turns and travels as one body on the world. A nut travelling on a turning screw is a slide coupled to a hinge. A screw in a chain, a coupling or a closed loop, or with `noback` or `duty_cap`, is refused by name.
- The thread's normal force leaves out stop, coupling, loop and friction multipliers, so a screw clamped against a stop shows no torque-tension.
- A self-locking screw with too little inertia about its axis is refused (exit 65), the message naming the inertia to give.
- A screw's momentum row can fall under its own rounding when `M_g |v| / h` is over about 4.5e7 N; the step then halves to its floor and fails without a name.
- The `motor_stall` monitor compares a screw's rate in m/s with a turn rate; it matters only on a screw whose motor sets `stall_window`.
- The design check judges a joint spring on an undriven joint at its lay only; a lid falling past its travel is left to `spring_travel`.
- `screw_torque` is the friction's torque only, 0 at frame 0; the motor's is `motor_torque`.
- A joint spring's colour scale is the largest moment over the frames loaded so far, so its colour can step until the run is fully loaded.

## 1.13.0 - the closed loop (tag `involve-v1.13.0`, 2026-12-05)

Bodies could only form a tree, so a four-bar, a crank and slider, a toggle clamp, a scissor lift or a parallelogram could not be written. This release adds the pin and the slot, which close a loop by joining a point of one body to a point or a line of another.

### Added

- `tendons.pins[]` (`name`, `body_a`, `point_a`, `body_b`, `point_b`, `axis` in `body_a`'s frame) holds two points together in the plane across the axis. Its two multipliers are the pin's reaction, and a pin does no work.
- `tendons.slots[]` (`name`, `body_a`, `point_a`, `body_b`, `line_point`, `line_dir`, `axis` in `body_b`'s frame) holds a point on a line of another body, one row.
- A scene with a pin or a slot is written as format version 9. At most `scene_bounds.PINS` = 4 pins and slots a scene; a fifth is refused by name.
- The reader refuses by name (exit 65) an unknown body, a body with no joint coordinate on its chain to the world, both ends on one body, a zero axis or line, a name used twice, more than `PINS` loops, and a pin whose points do not meet at the scene's pose within `scene_bounds.PIN_GAP` = 1e-6 m (the gap and the world points are named). The scene must be drawn closed; the reader never closes it.
- The step refuses at its start a spatial loop, a slot whose axis lies along its line, a change point at rest (a parallelogram laid flat), a redundant pin (two pins closing one loop in one plane, the pair named) and a `mu` on a joint a loop moves. A `drag` on such a joint is accepted.
- `tendon.npz` gains `pin_force` (each loop's force on its `body_a`, in the world), `pin_reaction` (the components along the pin's two normals) and `slot_reaction`, named by `meta.pins` and `meta.slots`, written only for a run that has one.
- The `loop_singular` event, once a spell, at a step whose loop rows' least singular value falls under the bound `sqrt(PIN_GAP / L)` (`L` the loop's span) or whose solve took the least-norm fallback with a loop row in it. It names the loop's pins with `sigma`, `bound` and `least_norm`.
- The design check closes each loop at the stroke's poses. Its `pin` class refuses a pin the drives leave open (an over-constrained table), and its `singular` class warns at a dead point, naming the coordinate and the pose (a toggle clamp at straight).
- The viewer's `pins=1` parameter on `/api/nodes` and `/api/turns`, documented in `ui/PROTOCOL.md`. A pin is drawn as a short pin along its axis at the joined point and a slot as its line with its riding point; both are hovered with their reaction, listed in the Components column's Pins section with show and hide, plotted and included in the CSV export. A `loop_singular` row selects its pin.
- Five ladder cases with closed forms: `fourbar` (against Freudenstein's equation), `crank_slider`, `parallelogram`, `scissor_lift` and `toggle_clamp` (the force amplification `1 / (2 tan alpha)`).
- `docs/model.md`'s "Closed loops" section and `docs/examples/15-linkage/`, a crank-rocker four-bar on a gearmotor whose claims hold the rocker's sweep (1.051827 rad) and the pin's peak reaction (6.4265 N), with a variant whose pivot is moved 1 mm and refused naming the pin.

### Changed

- No golden byte moved: `regen-golden` printed "moved against the previous outputs: 0 of 232 files". A scene without a pin or a slot reads, writes and runs as in 1.12.0, and every viewer answer without `pins=1` is unchanged.

### Known limits

- Loops are planar. Every joint on a loop's chains must turn about the pin's axis or slide across it; a spatial loop is refused by name.
- A pin is exact. It has no clearance, contact or friction in its bore.
- The design check poses only the drives' tables. A loop that only a motor moves is judged at its rest pose, so its dead points along the motion are found by the run's `loop_singular` event.
- The `singular` class judges poses and not the steps between them. On the toggle clamp the bound is met within 0.284 deg of straight.
- The reaction is first order in the step, as backward Euler's forces are.
- A least-norm step is blamed on every loop of the model, whatever made it singular.
- No slot scene ships as a file; slots are covered by tests that build one.

## 1.12.0 - the coupling (tag `involve-v1.12.0`, 2026-12-04)

A gear pair, a rack and pinion, a worm drive and a gear train are, to the mechanism, a ratio between two joint coordinates with a loss and a dead band. This release adds the coupling, which states that ratio, its efficiency and its backlash.

### Added

- `tendons.couplings[]`: `name`, `body_a`, `body_b`, `ratio` (`q_b` per `q_a`) or `pitch_radius_a` and `pitch_radius_b`, `efficiency` (0 to 1, default 1) and `backlash` (in `body_b`'s units, default 0). A scene with one is written as format version 8.
- The coupling holds `q_b - ratio q_a` within a dead band of `backlash` centred at the scene's pose. Inside the band the coupling carries nothing; at an edge it seats and holds, and teeth that meet across the band lose their closing speed's kinetic energy as a stop's catch does.
- When `ratio` is left out it is derived from the pitch radii: two hinges mesh outside at `r_a + r_b` or inside at `|r_b - r_a|`, and a rack takes the pinion's radius with its sign from the side the rack lies on. A pose the radii do not fit within `mesh_fit` (1e-6 of them) is refused by name.
- The loss is a friction in the mesh. Driving from `body_a`, `efficiency` of the power reaches `body_b`; driven back, `2 - 1 / efficiency` reaches `body_a`. At an efficiency of one half or less the mesh self-locks, so a worm written as `body_a` cannot be back-driven. The loss's work is booked in the energy record's `slide`.
- A held train of lossy stages is held by the stage nearest the load, as the textbook splits it.
- The reader refuses by name (exit 65) a body with no joint coordinate, both ends on one body, joints on different parents (a moving carrier), both coordinates given by drives, a cycle of couplings, a ratio of 0, an efficiency outside (0, 1], a negative backlash, a pitch radius where the pair has none, a name used twice, and values past the `RATIO`, `PITCH_RADIUS` and `BACKLASH` bounds.
- `tendon.npz` gains `coupling_force`, `coupling_d` and `coupling_loss`, named by `meta.couplings`, written only for a run that has one.
- The `coupling_band` event, one per crossing of the dead band, names the coupling, its edge, `d` and the force.
- The design check's `coupling` class refuses a rack whose slide is not across its pinion and warns on a mesh of efficiency at or under one half driven from `body_b`'s side alone.
- The viewer's `couplings=1` parameter on `/api/nodes` and `/api/turns`, documented in `ui/PROTOCOL.md`. A coupling is drawn as pitch circles turning with its bodies (a rack as its pitch line), hovered with its ratio, torque and band state, listed in the Components column's Couplings section with show and hide, and its three arrays are plotted and in the CSV export.
- Seven ladder cases: `coupling_hoist`, `coupling_rack`, `coupling_worm`, `coupling_backlash`, `coupling_arm`, `coupling_backdrive` and `coupling_train`.
- `docs/model.md`'s "Couplings" section and `docs/examples/14-gearbox/`, a motor through a two-stage reduction to a drum lifting a load, with a variant whose self-locking second stage holds the load and one with the drum moved off its mesh, refused naming the coupling.

### Changed

- No golden byte moved: `regen-golden` printed "moved against the previous outputs: 0 of 232 files". A scene without a coupling reads, writes and runs as in 1.11.0, and every viewer answer without `couplings=1` is unchanged.

### Known limits

- One declared efficiency and no lead angle. The back-driven share is `2 - 1 / efficiency`, and the mesh locks at one half where a textbook worm locks at `(1 - mu^2) / 2`; the gap is bounded by `mu^2 / 2` in efficiency.
- No moving carrier. Both joints must share a parent, so a planetary train with a moving carrier is refused by name.
- No teeth. Tooth contact, bending and mesh stiffness are not modelled, and the pitch circles of a worm or of a typed ratio are a drawing.
- A held self-locking train is statically indeterminate where no stage holds with room to spare. The step then takes a least-norm split, so a stage's `coupling_force` is one admissible split while the totals are determinate. Two lossy drivers into one body are not covered.
- `coupling_loss` on a halved step books its end force over the whole step, sums to `slide` only without joint friction, and `coupling_band` is judged at output frames.
- The reader's cycle check is cubic on a chain of couplings, far past any printed mechanism.
- Belts and couplings across a closed loop are not supported.

## 1.11.0 - the mechanisms a maker prints (tag `involve-v1.11.0`, 2026-12-04)

This release is a catalogue. The mechanisms a maker prints are written down as ladder cases under `tests/ladders/`, each with the answer it must give, and the ones Involve cannot run yet are refused by name for the capability they wait for. The solver, reader, outputs and viewer did not change.

### Added

- `docs/mechanisms.md` ("what Involve models"), a table of 44 mechanisms in a maker's words with the capability each needs, its cases and its state (runs, or waits for a named capability). A test fails when the page and the cases disagree.
- Five cases that run today, shipped under `examples/ladders/`: `drawer_slide`, `winch_stall`, `counterweight_lid`, `pendulum_drag` (a pendulum slowed by its hinge's friction) and `gimbal_angles`.
- Thirty waiting cases, each written in the fields its capability would add and refused by the reader at that field: the coupling, the closed loop, the screw joint, the torsion spring, contact between patches, a law between two coordinates, the belt, joint reactions, joints of more than one axis and force laws.
- The proposed fields for each capability are written at the head of its section of `crates/involve/tests/ladders.rs`. They are a proposal and may be renamed by the release that implements them.

### Changed

- No golden byte moved: `regen-golden` printed "moved against the previous outputs: 0 of 232 files". Every scene written for 1.10.0 reads, writes and runs as it did.
- `pin-project-lite` moved from 0.2.17, yanked on crates.io, to 0.2.19 in `Cargo.lock`. It is in no release target's default graph, so no binary byte changed.

### Known limits

- A drum winds the cord's rest length, so a winch's stall tension follows the cord's stretch: 6.2402647739 N on `winch_stall` against the rigid cord's 6.25 N (of order `T / (2 EA)`).
- A waiting case's tolerances are a proposal's and do not bound the compliance of its capability's own constraint.
- The reader refuses the first unknown key in file order, so a waiting case whose keys are reordered fails its check by name.
- Contact between meshes is not in the catalogue. Contact is between declared patches or by a declared law, as cords meet declared guides.

## 1.10.0 - the runner (tag `involve-v1.10.0`, 2026-12-01)

A sleeve or band lying on a part now presses on it, is held by friction against it and bunches where friction holds it. This release adds the runner, a cord node that slides along a `cylinder` guide of its body with Coulomb friction, so a sleeve becomes a route of twisted segments over runners and the bunch lands where the solve puts it.

### Added

- The node type `runner` in `tendons.cables[].nodes[]`, with a `body`, the `guide` it slides along (a `cylinder` of that body), its `point` as laid and the `turns` of the segment it starts. It stands between two twisted segments or between a twisted segment and an `end`.
- A runner is a material point of the sleeve. Its place along the guide and its turn about it are each held by Coulomb friction bounded by `mu N`, where `N` is the pressure of the twisted segments either side (`T sin^2(a) / r` a unit length). At the guide's `z0` or `z1` the runner stops and the end carries the rest.
- `bears_on: [{cable, node}]` on a twisted segment or a runner names a `via` or `wrap` of another cord on the same body. That node's holding bound gains `mu N` of the summed bearers, so a sleeve adds friction to what runs inside it.
- A runner's slips are booked in the energy record's `node`.
- A scene with a runner or a `bears_on` is written as format version 7. The reader refuses by name (exit 65) a guide that is missing, not a cylinder or on another body; a runner first or last on its route, beside a via or without a twisted side; a `bears_on` naming a missing cord, a node past its route or a node on another body; and a sleeve's runners on more than one guide, a sleeve segment without a twist, a hinge off the axis or a runner laid off its track.
- `tendon.npz` gains `runner_z` (m), `runner_friction` (N) and `runner_normal` (N), named by `meta.runners`. `twist_angle` and `twist_length` have a column for each of a sleeve's segments.
- The `runner_end` event, once a spell, when a runner reaches its track's end, naming the end, the place, the friction and the normal force. `twist_slack` names the segment of a sleeve it is on.
- The design check's `twist` class judges each segment's stretch against its own `max_stretch` and notes the sleeve's pressure profile and the friction it adds to each `bears_on` node.
- The viewer's `runners=1` parameter on `/api/turns` gives each runner's place, normal force and friction; `/api/nodes` answers `type: "runner"` with its guide and laid `z`. The tube is drawn in sections at the runners' places, each segment's fibres at its own twist and its slack as folds in its own span. Each runner is drawn as a collar, hovered with its place, normal force and friction.
- Three ladder cases: `sleeve_friction`, `sleeve_bunch` and `sleeve_strings`.
- `docs/model.md`'s "Runners" section, the recipe "A sleeve on its core, whole" in `docs/building-scenes.md`, and `docs/examples/13-sheath-core/`, a sheath of 32 twisted segments over 31 runners on its core. It bunches at the ring 15.02 mm deep and adds 1.40849 N of friction to the strings' via; its README explains how the runner count was chosen.

### Changed

- The viewer no longer gathers a sleeve's folds at the ring by convention; the folds sit where the runners put them.
- No golden byte moved: `regen-golden` printed "moved against the previous outputs: 0 of 232 files". A scene without a runner or a `bears_on` reads, writes and runs as in 1.9.0, and every viewer answer without the new parameter is unchanged.

### Known limits

- A runner's guide must be a `cylinder`; a cone, a drum's helix or a face is refused by name.
- Friction acts along the guide's axis and about it, each its own row. The fabric never slides along its own fibre over the core.
- The two friction rows form a box, which can hold up to sqrt(2) `mu N` where an exact cone holds `mu N`.
- Coarse runners on a steep lay lock. At a lay where segments carry less than `2 / mu` rad beside slack, the end state depends on the path.
- The bunch's depth and the strings' slide depend on the runner count; the example's claims are those of 32 runners.
- The design check does not move a runner; at every judged pose runners stand at their lay.
- In the viewer, a slack below rounding still draws folds of near-zero height, and the hover gives the friction's share `|F| / N` rather than mu.
- Fabric off its surface, folds as geometry, self-contact and a runner on a cord without a twisted segment are not modelled. The scene format reference still says the tendon mode refuses a runner and a `bears_on`, which it no longer does.

## 1.9.0 - the twisted segment (tag `involve-v1.9.0`, 2026-12-01)

A fabric sleeve or a twisted string can now be part of a run, pulling as its stretch says and going slack where its path is shorter than its length. The twisted segment is a cord segment whose length is the helix between its two nodes, twisted by the relative rotation of their bodies about an axis, which also covers the twisted string actuator.

### Added

- `twist` on a cord's first `end` node: `radius`, `turns` (laid at the scene's pose, fractional allowed), `axis` (in the node's body's frame) and `point` on it (the body's origin when left out). The segment's length is `P = sqrt(S^2 + (r theta)^2)`, and its tension is the cord's law on `P`.
- The segment pulls `T S / P` along the axis and turns its body with a torque `T r^2 theta / P`. Its `EA`, lay, slack law, damping and `cable_overload` are the cord's.
- A hinge on either node's chain about another axis is refused (exit 65), naming the body and the angle off (`TWIST_PARALLEL` = 1e-6 rad).
- The route check judges the fibre's helix (24 pieces a turn) rather than the chord.
- A scene with a twist is written as format version 6. The reader refuses by name a twist on a `via`, a `wrap`, a drum, the route's last end or a route that is not two ends, and a radius, axis, `turns` or `max_stretch` outside its bound. Two new `involve limits` keys: `scene_bounds.TWIST_TURNS` and `scene_bounds.STRETCH` (`max_stretch` above 1, at most 10).
- `tendon.npz` gains `twist_angle` (rad) and `twist_length` (m), named by `meta.twists`, written only for a run with a twisted segment.
- The `twist_slack` event, once a spell, at the spell's first output frame.
- The design check's `twist` class refuses a segment stretched past its `max_stretch` at rest or at the stroke's poses, and notes slack poses without warning.
- The viewer's `twists=1` parameter on `/api/nodes` and `/api/turns`, documented in `ui/PROTOCOL.md`. A twisted segment is drawn as a tube of its radius with eight fibre helices, coloured by stretch up to its `max_stretch` (1.5 where none is declared), its slack drawn as folds. It is carried by its cord's row, its turns and length are plotted and in the CSV, and `twist_slack` is on the event strip and marked in 3-D.
- Four ladder cases: `twist_statics`, `twist_stroke`, `twist_actuator` and `twist_swing`.
- `docs/model.md`'s "Twisted segments" section, the recipes "A twisted string, whole" and "A twisted sleeve, whole", and two examples shipped packed: `docs/examples/11-twisted-string/` (a motor stalling a string pair under 1 kg, lifting it 89.7 mm at 68.24 turns) and `docs/examples/12-sheath/` (a sleeve's stroke with its slack window and a `max_stretch` variant the design check refuses).

### Changed

- No golden byte moved: `regen-golden` printed "moved against the previous outputs: 0 of 232 files". A scene without a twist reads, writes and runs as in 1.8.0, and every viewer answer without `twists=1` is unchanged.

### Known limits

- A twist is supported only between two `end` nodes; next to a `via` or a `wrap` it is refused by name.
- The radius is constant. Strands bedding into each other, a fabric's thinning and its pressure on what runs inside are not modelled.
- The drawn line's point count is fixed at the lay (at most `TWIST_PIECES_MAX` = 2400), so a segment twisted far past its lay is drawn coarser.
- Run-out and the design check's `cord_clearance` read the chord; only `twist` and the run's route check read the helix.
- `twist_slack` is frame-resolved: at most one output interval late, and a spell between two frames raises none.
- In the viewer the folds are a drawing, the fibres are 1-px lines of one colour, and a refusal of `twists=1` does not name the cord.

## 1.8.0 - what is seen is what is picked (tag `involve-v1.8.0`, 2026-11-30)

Clicking a part behind a translucent one chose the wrong thing, and fading or hiding a part meant finding its row. In this release a click chooses what is drawn nearest under the pointer, and a small popup beside it adjusts the part's opacity or hides it.

### Added

- A popup opens when a part is chosen, with its name. A body's popup has an opacity slider and a show box; a cable's or a spring's has the show box. Each has a Hide button, which hides the part and lets the selection go. The popup and the part's row share one state.
- By mouse the popup sits up and to the right of the pointer (`POPUP_GAP_PX` = 10 px off), flipping or sliding where there is no room. By touch it is centred above the tap, or below it where there is no room above. Chosen from a row or an event, it sits beside the part. It follows its point as the view moves.
- The popup is a named `role="dialog"`: the first Tab moves into it, each control is named for its part, and Escape closes it and returns focus.
- A reload keeps each body's opacity. The saved view state gains an optional `opacity` field by body name, written only for a body below 1.

### Changed

- A click or a tap chooses what is drawn nearest under the pointer among shown bodies above opacity 0 and shown cords and springs. A body at partial opacity is picked; to reach what is inside it, hide it. The hover's tooltip names the same thing.
- A cord or spring lying behind a drawn surface by more than its drawn radius now belongs to that surface. A cord is still found within a few pixels of its line where it is drawn in front of or on a surface. A turn wound on a drum still chooses the drum.
- A click or tap on the background lets the selection go, as Escape does. A drag, the ruler's clicks and the double-click's pivot do not.
- Hovering a cord now casts a ray, about 9 ms median on a run of about 332,000 faces against 0.2 ms before, under a 16 ms frame.
- No golden byte, scene field, `involve limits` key or protocol answer moved.

### Known limits

- The hover cost at a cord point grows with the faces drawn.
- A hidden cord nearer on screen can shadow a seen cord's reach, after which the body behind wins.
- A cord chosen from its row while hidden has no popup in sight.
- The popup's free area is one rectangle, so with the read-out card open it can flip left when it would fit above the card.
- At 360 px with the side column open, most parts lie under it and their popup waits until the column closes.
- A hand-edited view memory can hold an opacity off the slider's 0.05 step, and bodies sharing a name share one opacity.

## 1.7.2 - the handover's crawl (tag `involve-v1.7.2`, 2026-11-25)

1.7.1 made a scene whose cascade hands over to the slides' friction run to its end, but that handover took minutes where the rest of the run took seconds. This release makes such runs about 13 times faster and has the run's summary count its rescues.

### Added

- `summary.md` says `N steps solved by the rescue (M of them by its third pass)` and the run's line on stdout adds `, N rescued`, only when there were any, so a run without a rescue keeps every byte.

### Changed

- A rescue that solves a step now arms the run for `RESCUE_ARMED` = 128 clock steps, renewed by each solved rescue. While armed, a step that fails after `RESCUE_DEPTH` = 1 halving or more goes to the rescue at that length instead of being halved to the floor. Armed rescues are `solver.rescue` events and are counted.
- On the reported scene the run is 13.2 times faster than in 1.7.1, with 6.08 times fewer Newton iterations (194,092 against 1,179,916) and 285 rescues against 8,506.
- A run that never needs the rescue takes the same steps to the byte. No golden byte moved: `regen-golden` printed "moved against the previous outputs: 0 of 232 files".
- Runs that rescue move from their first rescue on, since later steps are rescued at a coarser length. On the reported scene positions moved by up to 5.29e-5 m before the handover and angles by up to 6.48e-2 rad after it; its 36 events keep their kinds. The packed ladder runs that rescue were rewritten.

### Known limits

- Two of the reported scene's variants still stop: damping 0.002 s on every cord (at t = 1.429102 s) and a step of 1e-5 s (at t = 3.213860 s).
- A higher capstan amplification still stops: `handover_corner` at 20 and 30 turns.
- The third rescue pass's floor on mu and the value of `RESCUE_ARMED` are measured, not derived.
- The test guarding the halvings would let a partial regression of up to about 5 times pass.

## 1.7.1 - a cascade's handover to friction (tag `involve-v1.7.1`, 2026-11-22)

A patch for runs that stopped with "the step does not converge" when a cascade's chain cords went slack across sections held by friction. No golden byte, scene field, viewer answer or dependency moved, and a run that never needs the fix takes the same steps to the byte.

### Added

- A rescue for a step that fails at the halving's floor while its residual is above the float floor (`docs/model.md`, "The step"). It solves the step again from the same guess: first with every node on its capstan law, then with the hold rule, each Newton step stopping where the first equation changes piece. Where both passes fail, a third pass rounds each node's and each undamped segment's corner by a force that shrinks as the residual falls. A step is accepted only on the unrounded equations.
- A `solver.rescue` event under `INVOLVE_TELEMETRY` for each rescue, giving the step, whether it was solved, its passes and its Newton iterations (`docs/cli.md`).
- Three ladder cases with derived answers, shipped as examples under `examples/ladders/`: `friction_handover` (a chain goes slack and two stacked slides come to rest on their joints' friction), `chain_catch` (a slack line over a 14-turn capstan comes taut across stuck slides) and `handover_corner` (the handover at 14 turns, a segment resting at its slack corner).

### Fixed

- A run stopped with "the step does not converge" (for example at h = 3.91e-07 s) when chain cords over a capstan went slack, or came taut, across slides held by joint friction. Where a cord crosses slack, a node's equation changes piece by a factor of up to 3.5e7, and the Newton step kept landing on the other piece or cycling between the two. The reported scene now runs to its end at 4.548 s with its default step and tolerance.

### Known limits

- A run that needs the rescue can be slow. The reported scene runs to its end in about 48 times the wall time 1.7.0 took to reach its stop, almost all of it in a 14 ms stretch of the handover.
- Two variants of the reported scene still stop, later than on 1.7.0: damping of 0.002 s on every cord, and a step of 1e-5 s. A `newton_tol` of 1e-6 now runs to its end.
- A higher capstan amplification still stops: `handover_corner` at 20 or 30 turns. The fix is tested at 7 and 14 turns.
- The third pass's floor on the rounding force is measured rather than derived. At 14 turns the rounded system's zero can lie 6.6 `newton_tol` from the exact one, and no step is accepted on the rounded system.
- `summary.md` and the run's line on stdout do not count rescues; only `INVOLVE_TELEMETRY` does.

## 1.7.0 - springs in the viewer (tag `involve-v1.7.0`, 2026-11-20)

Springs now appear in the viewer everywhere cables do, the scene file can give a spring's size and an element's colour, and the camera's zoom and pan are fixed. The solver is unchanged and no golden byte moved. A scene written for 1.6.0 reads and writes back to its own bytes and runs the same, and the 150 frozen viewer responses hold.

### Added

- The side column is now "Components", built from what the server reports. It has a Springs section after Cables, with a count and one row per spring with show and hide, its hover tied both ways to the drawn coil. A hidden spring stays hidden across a reload.
- A spring's force and length are plot quantities, in N and the settings' length unit. The length plot draws `min_length` and `max_length` dashed, and the CSV export carries the plotted quantity.
- Cables and springs are selectable as bodies are, by a click in the view or on the row. A selected cable shows its largest tension, overload share and laid length; a selected spring shows its force, length, `k` and rest length. The plot defaults to that quantity, and the row is revealed in the column without moving the view.
- Scene format version 5. `tendons.springs[]` reads optional `diameter`, `wire_diameter` and `turns`, and bodies, `tendons.cables[]` and `tendons.springs[]` read an optional `color` (`"#rrggbb"`). Only a scene that gives one is written as `involve_scene` 5; every other scene keeps its version. The reader takes 1 to 5 and refuses 6 by its number. The solver and outputs ignore sizes and colours.
- The design check warns when `wire_diameter` is at least half of `diameter`, and when `min_length` is under the solid height, (`turns` + 2) x `wire_diameter`. `involve limits` gains `design.spring_end_coils` and `design.spring_wire_share`.
- Elements are drawn in their scene colours. Cables stay coloured by tension unless the View's "colour cables by" says scene. The column's swatches, the hover and the CSV headers name the colour and its source.
- Two protocol parameters, both refused by name, bounded and fuzzed: `springs=1` on `/api/turns` (each spring's force and length a frame) and `looks=1` on `/api/run` and `/api/nodes` (colours and spring sizes). Without them every answer is byte for byte 1.6.0's.
- `examples/ladders/` holds all 14 ladder cases from `tests/ladders/`, each a scene with its run beside it. The examples archive grows from 170,389 B to 839,909 B.
- `CONTRIBUTING.md` requires a new kind of scene element to appear in the viewer everywhere its nearest existing kind does, held by two tests.

### Changed

- Every cable and spring wire is drawn at its true diameter, and the 3-pixel minimum is gone. Where a tube is thinner than 2 px on screen, a 1.5 px hairline in its colour runs along it. The width control reads "drawn N× its diameter", 1× by default, and also widens springs.
- A spring's coil is drawn at the scene's diameter, wire and turns, its pitch the current length over the turns. Without sizes the coil is 1 % of the scene's size, and the hover says the size is the viewer's.
- Marks drawn over an element (selection, hover, event) are chosen to stand off the colour the element is drawn in, in both themes, with a fixed fallback list where the theme's mark does not.

### Fixed

- The wheel's zoom stalled at the inner bound. Every zoom now carries the target forward there.
- The pan crawled after a deep zoom. A pan or zoom over a surface now keeps the grabbed point under the pointer.
- A spring's coil was drawn outside its attachment points, its straight legs reading as hinges. The end turns now taper onto the attachment points.
- Under heavy CPU load a double tap could be read as two single taps. A double click or tap is now timed by its events' own timestamps.

### Known limits

- A selected spring's outline can be faint while the pointer is still on it, because the outline is measured against the spring's colour and not its hover colour. Moving the pointer off restores it.
- A coloured body's highlighted edges are not checked against the background and can vanish into it (a `#00ddee` body in the dark theme, for example). The selection box round a body stays visible.
- The mark on a hovered cable or spring is measured on its colour as given, not on its blend.
- The marks leave no margin for the canvas's 8-bit blend; a few hundred line marks fall just under their contrast target once rounded.

## 1.6.0 - the spring (tag `involve-v1.6.0`, 2026-11-18)

Adds the spring, the first capability to enter by a ladder of cases with known answers. A scene gains `tendons.springs[]`, and a scene with a spring is written as format version 4. No golden byte moved, a scene written for 1.5.0 reads and writes back to its own bytes and runs the same, and the 150 frozen viewer responses hold. The integrator is unchanged.

### Added

- The `tendons.springs[]` scene field: two bodies' points, or a body's and the world's, with `stiffness`, `damping`, a `preload` or a `rest_length`, and an optional travel from `min_length` to `max_length`. The reader refuses by name an unknown field or body, a stiffness not above zero, negative damping, a preload given with a rest length, a repeated name, and a travel whose shortest is not under its longest.
- `stiffness` is bounded to above 0 up to 1e9 N/m and `damping` to 0 to 1e6 N s/m. `involve limits` gains `scene_bounds.STIFFNESS` and `scene_bounds.SPRING_DAMPING`.
- The spring law P = k (L - L0) + c dL/dt along the line between its ends, with its stored energy booked in `elastic` and its damper's loss in `damp`. A spring with no rest length or no line is refused (exit 65); one whose ends pass through each other stops the run naming it (exit 1).
- `tendon.npz` gains `spring_force` and `spring_length` on a run with a spring, and a run reports a `spring_travel` event when a spring leaves its travel.
- The design check's `spring` class refuses a spring beyond its travel at rest or at a pose of the stroke.
- The viewer draws a spring as a coil and names it under the pointer with `k`, its length and its force, served by `/api/nodes?springs=1`.
- Five ladder cases under `tests/ladders/` (preloaded equilibrium, natural frequency and damped decay, in series with a cord, against a stop, and slip under friction), a Springs section in `docs/model.md`, and the example `docs/examples/10-spring`.
- `examples/` ships each scene's run as `NAME.isim` beside `NAME.iscene`, so a run opens in the viewer without running anything. `involve run NAME.iscene --force` inside the folder reproduces it. `tools/pack_examples.sh` refuses a scene without its run (exit 66).

### Changed

- The memory estimate counts springs: a frame's tendon arrays are 824 B on a run with springs, against 776 B.
- A release page now carries the version's own CHANGELOG section, cut by `tools/release_notes.sh`, which refuses a section that is missing, empty or over GitHub's limit (exit 65).

### Fixed

- A damped cord caught over a rough via onto a rough slide (2 ms damping) halved its step without end at the slide's stick/slip switch. A slipping slide's friction row now carries its bound's derivative, and the case runs at h, h/2 and h/4.

### Known limits

- A version-3 scene that carries springs is read, and written as version 4, instead of refused. No release ever wrote one.
- The model does not hold a spring to its travel. The design check refuses one beyond it, and a run reports `spring_travel` and goes on. The check poses the drives alone, so a spring on an undriven joint is judged as laid.
- A spring has no contact at zero length; its ends passing through each other stops the run.
- Backward Euler's energy loss on a ringing spring is first order in the step: `spring_ring` loses 2.4 % of its energy scale over 0.25 s at h = 0.1 ms. On a lightly damped spring that rings for long, the method's damping adds to the physical one in proportion to h w^2 T.

## 1.5.0 - the run file, the cable and the camera (tag `involve-v1.5.0`, 2026-11-18)

A loose scene now runs without `--out`, the viewer draws each cable in one colour and one diameter, and the view can turn about a point the user fixes. No golden byte moved and no scene field was added; a scene written for 1.4.1 runs under 1.5.0 and means the same. The protocol and the 150 frozen viewer responses did not move.

### Added

- A double-click (or double tap) on a body or cord fixes the point the view turns about, shown by a ring while the view turns. A double-click on empty space, or Reset view, returns it to the model's centre. The pivot keeps its pixel through any turn, wherever a pan moved the target.
- Two mouse schemes in Settings (View, Mouse): Involve's, the default and unchanged, and Fusion 360's (middle-drag pans, Shift and middle-drag orbits, the wheel zooms to the cursor, the left button chooses a body). Changing the scheme moves nothing on screen.

### Changed

- `involve run scene.json`, or `involve run folder/` holding one, with no `--out` now writes `NAME.isim` in the scene file's folder, named as `involve pack` names a scene (`wheel/scene.json` writes `wheel/wheel.isim`). 1.4.1 refused this with exit 64. Two loose scenes that would write one file are refused (64).
- An existing `NAME.isim` is refused (exit 74) unless `--force` is given. A loose scene that does not exist, with no `--out`, now exits 74 instead of 64. Every other input and every `--out` form writes what 1.4.1 wrote.
- A cable is drawn in one colour along its whole length, from its largest segment tension that frame on the run's fixed scale. It is drawn slack only when every free segment is slack, and turns wound on a drum take the cable's colour. A cable wholly wound keeps the "stored" colour.
- A cable is drawn at one diameter, its own, with the on-screen minimum applied to the whole cable. A slack cable is no longer drawn thinner.
- The pointer still reads each segment's own tension, with the cable's largest beside it, and the legend gains the line "each cable at its largest tension now".

### Fixed

- `tools/fetch_reference.sh` failed because it asked only the latest release for the reference set. It now takes the newest release that carries it and fails by name when none does. `tools/pack_reference.sh` splits an archive over GitHub's 2 GiB asset limit into parts, and `tools/check_reference.sh --from` joins and checks them.

### Known limits

- The pivot is a world point. It is not attached to the body or cord it was picked on and is not kept across a reload. On a cord it sits on the cord's centre line, at most its drawn radius behind the surface.
- A double-click is two clicks within 500 ms and 10 px (`DOUBLE_MS`, `DOUBLE_PX` in `keys.ts`), not the system's setting, and there is none while the ruler is out. Touch is the same in both schemes.
- `tools/fetch_reference.sh` looks at the newest 100 releases. Until a release carries a packed reference set, the fetch stops and says so.

## 1.4.1 - the public repository standing alone (tag `involve-v1.4.1`, 2026-11-17)

A documentation patch so the repository can be built, tested, contributed to and released from its own files. No code path changed, no output byte moved and no scene field was added.

### Changed

- The build and test commands are now in `CONTRIBUTING.md`'s "Building and testing", and the fourteen ground rules every change keeps are its "Ground rules".
- Comments, `CONTRIBUTING.md`, the docs pages and crate descriptions no longer cite files outside the repository; each names the release or the CHANGELOG section that holds the fact.
- `README.md` gains "How this is developed".
- `.gitignore` drops rules for files that are not in the tree.
- `tools/fuzz.sh` checks its `cd`.

## 1.4.0 - the clean-up before the ladders (tag `involve-v1.4.0`, 2026-11-15)

The Newton direction is now computed in Involve's own arithmetic, the test oracles are now Involve's own output and derivations, and a harness of cases with known answers is in place for the capabilities to come. Golden bytes moved (below). No scene field changed: a scene written for 1.3.1 runs under 1.4.0 and means the same, and the protocol and the 150 frozen viewer responses did not move.

### Added

- `regen-golden` (`tools/golden`, crate `involve-golden`) runs the golden and smoke runs with the release binary built from HEAD, prints what moved per run, and writes the digests and smoke files (`--dry-run` writes nothing). It writes only files whose digest moved.
- The ladder harness, `crates/involve/tests/ladders.rs`. A case is a folder under `tests/ladders/` with a derivation from the scene's own numbers, checked by convergence (errors halving with the step), invariance (translated and rotated runs agree within bounds derived from `newton_tol`) and energy (the balance's step-free part held within a bound at every frame). Seven cord cases ship with it.
- The golden check runs in the fast tier, with the 58 golden scenes and their meshes under `tests/golden/`.
- A `solver.stall` telemetry event.
- `CONTRIBUTING.md` gains "Output bytes" (a golden byte moves only in a named change, regenerated by `regen-golden`) and "Adding a capability" (the ladder method). `docs/model.md`'s "The energy balance" says how the tests hold the balance.

### Changed

- The Newton direction is solved by a textbook partial-pivot LU in `linalg.rs`, with the step's products and dots summed in one stated order. The port of OpenBLAS's kernels is removed; nalgebra's SVD remains only as the least-norm fallback. `regen-golden` printed "moved against the previous outputs: 79 of 232 files, 27 of 58 runs".
- Over the golden runs and sweeps, halvings went from 234 to 227 and Newton iterations rose 0.12 %.
- Instruction counts fell 23 to 27 % on the reference mechanisms (one stroke from 7.871 G to 6.057 G instructions), since the plain elimination skips the zero multipliers of the sparse Jacobian. The x86-64-v3 baseline now buys speed only: at x86-64-v2 the goldens are the same bits at 6 to 9 % more instructions.
- Every file a test compares bytes against is written by Involve. `writer_version` and the hidden `INVOLVE_TEST_WRITER_VERSION` hook are removed, and `trajectory.npz` is digested with its writer version masked, so a version bump moves no golden.
- The reference set is pruned to what is read, from 2,117 files and 3,029,617,742 bytes to 1,821 and 2,850,034,725. `tools/check_reference.sh --prune` deletes what the manifest does not list.
- An undamped counterweight at `newton_tol` 1e-14 is accepted at its own step, where it was halved to 1,280 parts.

### Fixed

- A cord stiff enough that a short taut segment's tension could not resolve finer than `newton_tol` sent every step down the whole halving tree (2 ms of scene in 61 s). Such a step is now accepted at float64's floor at its own size (0.23 s).
- The split's locate stalled at a kink where a node holds a segment at its rest length, ending at its cap or wider than `split_tol`. It now aims by the taut side's secant and bisects when two solves do not halve the bracket, so `solver.split_iters` is 60. Outside the golden set this moved runs by small amounts (tensions by up to 0.28 N, positions by up to 2.2e-5 m), with every exit status and outcome line the same.

### Known limits

- A damped cord caught over a rough via onto a rough slide (2 ms damping, 5e-5 s) does not converge at the slide's stick/slip switch.
- Long stick-slip runs on the largest reference mechanism move past the platform tolerances under any change of the Newton direction's last bit. One such run can reach a statically indeterminate pair where the step does not converge, which 1.4.0's own path does not enter.
- The energy check's bound does not count a cord's pull within the frame of a stop's catch, and a few reference runs are exempted at named frames.
- No macOS build is produced.

## 1.3.1 - the patch after the solver batch (tag `involve-v1.3.1`, 2026-11-15)

A solver patch. A damped cord's catch is now split at the instant the cord comes taut, a node's energy term is the friction loss and never negative, and a wrap that has come off no longer feeds energy in. No scene field changed: a scene written for 1.3.0 runs under 1.3.1 and means the same.

### Added

- A step in which a segment of a damped cord goes from slack to taut is split where the segment reaches its rest length, and the remainder runs from there. The damper's pull (`EA` x `damping` x e') now starts at the contact, where the Kelvin-Voigt law jumps; 1.3.0 ramped it in over the step. The two parts count as one step, so every frame's time is still its number over `output_rate` to the bit.
- The split's settings are in `involve limits`: `solver.split_tol` (1e-6 of the step), `solver.split_iters` (at most 8 solves), `solver.split_strain` (1, times `newton_tol` / `EA`), `solver.split_least` (1/256 of the step) and `solver.splits_per_segment` (1). Undamped cords are never split.
- `summary.md` says "N steps split at the instant a damped segment came taut" and the run line "N split", both only when a step was split.
- `INVOLVE_TELEMETRY` names a JSONL file the solver appends to, one event a line: `solver.split`, `solver.locate`, `solver.unsplit`, and `solver.node_terms` at a run's end. A file that cannot be opened or written is reported once on stderr and the run goes on. Unset, nothing is written and no run's numbers change.

### Changed

- A damped catch's first peak tension is closer to the law's. On sixty weights hung end to end at the default step: at a damping ratio of ten, 0.68 of the law's (0.28 in 1.3.0); where m / c is a step or less, 0.66 to 0.81 (0.28 to 0.44); four to fourteen steps, 0.87 to 0.98 (0.71 to 0.91); a ratio of 0.8 to 1.5, 0.975 to 0.989 (0.948 to 0.978). Where m / c is a few steps or less the share still depends on where in its step the cord comes taut.
- A node's energy term `node` books the energy flux across the node, `P (1 + e/2)` times the slide (and at least the tension difference times it), and a damped cord's carried stored energy goes under `damp`. It is never negative; before, it read as low as -2.7e-6 J on a counterweight over a frictionless sheave. On a frictionless sheave a damped cord's two segments can still make `node` larger than the drag alone. `docs/model.md` says what `node` books. No column was added.
- The fallback angle for a wrap's or drum's default `ref` is one constant, `solver.ref_fallback_x` in `involve limits`, and the docs print acos of it: 25.8 degrees (the scene format page had said 26).
- `involve limits` and `docs/model.md` say what `run_out_pass` (0.05) is a share of: the span's longest length.
- Golden outputs: moved 54 of 232 files. Only the energy array of 38 runs' `tendon.npz` and 16 `summary.md` energy lines changed: damped runs' `node` and `damp` by up to 6.24e-6 J, undamped runs' `node` and `balance` by at most 2.18e-13 J. Every other array is byte for byte the same. Of the 150 frozen viewer responses, 3 of the faults run's 19 moved. The five shipped examples are packed again for 1.3.1.

### Fixed

- A wrap that has come off (after `route_unwrap`) carries the tension through: its negative angle is read as zero, so the node carries the drag alone. Before, the capstan law used the negative angle, a sliding node held the smaller tension on the wrong side, and friction fed energy in (up to 1.33e-2 J of negative `against`).
- A segment that reaches its rest length and is held there (cord running over a node from a slack neighbour) is now located and split; a strain within the solve's resolution counts as slack.
- The shipped faults run's fold cord had its end driven straight through its via, a run-out since 1.3.0. Its end is moved 30 mm aside and its outputs made again.

### Known limits

- Between two stretched segments carrying nothing, cord runs over a node at the drag's pull (7e-9 N). Resolving it tighter stopped runs and multiplied step halvings, so the slide stays at the drag's resolution.
- Stick-slip friction runs are chaotic: a shift of 1e-13 s in step ends moved them 0.0136 rad mid-run. A golden change on such runs reflects the mechanism.

## 1.3.0 - the solver's standing faults (tag `involve-v1.3.0`, 2026-11-15)

Six solver behaviours that 1.2.1's documentation described as limitations are fixed.

### Added

- A motor's current and stalls are monitored. A motor with a `drives[].current` line (`i0`, `i_stall`, `limit`) has its current in `trajectory.npz`'s `motor_current`: `i0` while driven, plus (`i_stall` - `i0`) x |torque| / `stall_torque`, from the motor's own torque (0 while a `noback` holds the joint). The event `motor_current` fires when it passes `limit`, and `motor_stall` when the joint turns slower than `stall_fraction` x `noload_speed` x |duty| for `stall_window`. Before, these fields were read and ignored.
- The viewer reads the motor events' values in A, N m, rad/s and s.
- A segment that runs out ends the run with an event. A tail drawn up to its via or into its wrap's post, or an end driven through its via on a slack cord, stops the run at that step with exit 1, "cord C's segment N ran out at node K (the via on B)", and a last event `route_run_out` (`segment`, `node`, `span`, `length`, `rest`, `step_failed`). Before, the run stopped with "the step does not converge" and no event, or ran on with the end through the hole. The viewer states the event as a sentence and sleeves the segment. `docs/examples/3-capstan` has a variant whose tail runs into its post.
- An end that passes its node close beside it runs out too: a span turned round while shorter than `solver.run_out_pass` (0.05) of its longest. `docs/examples/5-drum`'s weight wound in past its take-off now ends at 0.8152 s, where it ran on with its tension climbing to 1.3e8 N. An end passing farther off swings round its node and runs on.
- `summary.md` says "N steps accepted with the residual at float64's resolution".

### Changed

- The run's clock counts steps. A frame's time is its number over `output_rate`, to the bit; the steps between two frames each end at their start plus h, the last at the frame itself, and a leftover under `solver.step_absorb` (0.01) of a step joins the last whole step. The summed clock had left tiny remainder steps (7e-12 s) that failed: the docs' undamped counterweight stopped at 7.01 s and now runs 20 s, and a `step` of 3.333333e-5 s or a rate of 99.99999 frames a second runs whole.
- Golden outputs: the counted clock moved 156 of 232 files (every frame's `t` by at most 4.41e-12 s, tensions by at most 1.9e-8 N, the stick-slip friction sweeps by up to 0.0136 rad mid-run). The run-out fixes moved 11 more: the faults run, whose fold cord end now sits 30 mm aside of its via, and three runs whose node slides at its drag between two stretched segments carrying nothing (by at most 7.25e-9 N). The 150 frozen viewer responses hold.

### Fixed

- A damped cord's catch runs. A cord with `damping` coming taut from slack over a via or a wrap nearly always stopped with "the step does not converge". The damping's rate is now the cord's own stretch's, counted from zero for a segment slack at the step's start; a node holds only where both its tensions are zero and a segment beside it is slack; and a stalled step on a taut cord whose `damping` is at least the step is accepted at float64's floor. Pairs laid slack over a post, weights dropped over a wrap, counterweights landing on a buffer and stiff damped cords at a step of 1e-5 s now run whole.
- `involve check` refuses a body whose mass would come from its mesh and density with `involve run`'s words and exit 65 (it passed with exit 0). A fixed body on the world takes its `density` as nothing; a fixed body carried by a parent is refused with words about its mass alone.
- A slide on the world whose friction entry names a hinge on the world as the body it slides on is refused by name, exit 65, by `run` and `check` (it took the hinge's material and nothing else).

### Known limits

- A damped catch's peak tension is the Kelvin-Voigt law's within about a percent up to a damping ratio of 0.8, 2-5 % low up to 1.5, and 9-29 % low where m / c is 3-14 steps. A heavily damped catch needs a shorter step. A stiff, damped cord that still stops runs at a larger `newton_tol` (3e-8 N for the one `docs/model.md` names).
- The model has no contact between a cord's end and its node, so the run-out share of 0.05 is a choice.

## 1.2.1 - the documentation (tag `involve-v1.2.1`, 2026-11-14)

A documentation release. The solver is unchanged.

### Added

- The documentation ships with the binary: `docs/` (its index `docs/README.md`, the scene format, the outputs, the limits, the viewer and its protocol, the command line) is a release asset of its own, `involve-<version>-docs.tar.gz`, covered by `SHA256SUMS`. `involve help` ends by naming the folder and the tarball.
- `docs/cli.md`, written from the binary: every command's help, every flag with its default, its bounds and the `involve limits --json` keys that hold its numbers, the exit statuses, the environment variables Involve reads, and a worked session on the capstan example with its real output.
- `docs/model.md` says what each part of a scene does when it runs, its numbers read back from `involve limits --json`.
- `docs/building-scenes.md` builds eight scenes step by step (a weight on a cord, a slide on an incline, a capstan, a hinge with a motor and a stop, a drum, a two-link arm, the design check and `acknowledged`, a mesh and a guide), each a file under `docs/examples/` with its numbers derived by hand and checked by a test. Then recipes, reading a run back, and a sketch's questions mapped to fields.
- `docs/examples/9-counterweight` (a buffer and a top stop beside the cord) shows a damped cord settled, ringing undamped, and a long undamped run stopping on a remainder step.

### Changed

- The help states every bound: `--max-memory`'s range (at least 1 byte, under 9.2e18 bytes); `--jobs`, `--max-steps` and `--max-frames` take one or more; `--jobs` with one scene and `-q` with `--progress` are refused; a scene.json, a folder or an `.isim` needs `--out`; `--port` takes 0 to 65535 (0 a free port); `unpack` into a folder that is not empty exits 74; `view` exits 65 on a damaged container; `involve` alone exits 64.
- `involve help run` and `check` say the start checks judge particle cables (`cables[]`) laid through a part, while a tendon cord through a part is the run's `route_through_body` event and the design check's `cord_clearance` finding.
- Three refusals say what to do: a mass from a mesh's density ("give the body its mass"), a `driven` body without a drive (naming an angle table, a velocity or a motor), and a hinge's joint entry naming a parent the hinge does not have.
- The refusals of a scene without a cord say a mechanism with none may carry one between two fixed bodies.
- The pages explain how to place a stop's two faces, how to lay a cord at one tension a segment, that the capstan formula is the inextensible limit, and that the first frame is the laid state with its forces 0.

### Known limits

- A cord with `damping` caught over a via or a wrap can stop the run with "the step does not converge": nearly always for a cord laid with `slack` catching a falling load, rarely for a counterweight laid at its working tension landing on its buffer. Lay the cord at its working tension and keep `damping`, or take it out if a catch stops and give the ringing time or a larger step.
- A segment shrinking to zero length stops a run with no event.

## 1.2.0 - the viewer as a workbench (tag `involve-v1.2.0`, 2026-11-14)

The viewer is rebuilt as a workbench laid out like VS Code, with a ruler, a pinned comparison frame and export. The scene format gains serial joints (`parent`), the tendon solver runs them, and `involve limits` prints the binary's constants.

### Added

- The workbench shell: a header with the version, an activity bar (Files, Bodies, View, Settings; the View's icon badged with the run's event count), one side column showing the active view, the 3-D view, and the player along the bottom. Views are foldable sections; the file tree has chevrons, indent guides and "Collapse all"; the settings follow VS Code's settings editor. In a window under 1000 px the column starts closed.
- Choosing an event marks it in 3-D (the segment sleeved, a node's arc sleeved or its point dotted, the body boxed). "Frame" on the events' line, or F, moves the camera to the chosen event's mark.
- An orthographic camera option, kept by Reset view and the standard views.
- A ruler in a Measure section: a distance between two points or an angle among three, snapped to a body's frame or a cord's point within 10 px, else to the surface under the pointer. It snaps only to what is drawn.
- Playback loop (L) and a pin (P): the pinned frame is drawn as a ghost, and the read-out and plot give both frames' values and the difference.
- Export: the 3-D view as a PNG at the window's size or 2-4 times it, with or without panels; the plotted quantity or every body's read-out as CSV over the run, in full precision with the units in the header.
- A body's `parent` in the scene format: a body may name the body its joint is on (an elbow's upper arm). Left out, it is the world, and the field is written only when set, so every existing scene reads and writes byte for byte. A chain ends at the world within 16 parents (`CHAIN` in `involve limits`).
- Serial joints in the tendon mode: a chained joint's axis and position move with its parent and its coordinate is relative to it, and the arm's inertia couples its joints. `trajectory.npz`'s poses are in world coordinates; `tendon.npz`'s `q`, `v` and `drive` are each joint's own.
- The viewer draws and reads a chain: rows say what a body is on ("Fore (hinge on Upper)"), and a coordinate is read on its parent ("angle on Upper", "travel on Arm").
- `involve limits` (text, or `--json` as one document): every bound of the scene format, the formats' versions, `involve run`'s defaults and caps, the solver's tolerances, the design check's thresholds, the viewer's server bounds and the exit statuses. `docs/limits.md` is generated from it, values print as the shortest decimal that reads back, and a key once printed is never renamed or dropped.
- `/api/events?cords=1` adds each event's tendon `cord`; `/api/run?chain=1` adds each body's `parent`. Without the parameters the answers are unchanged.
- `ui/README.md` lists what no output file holds: a particle run's slide drive and stop forces, and a tendon run's motor current (NaN in every frame).

### Changed

- The 3-D view moves only when the user moves it. Opening, switching, resizing or folding panels, the plot strip and mesh detail changes no longer re-fit the camera. The fit is made on Reset view, a standard view or a run opened, and once the user moves the camera no load re-frames it.
- A step stalled at the smallest step with its residual at float64's resolution is accepted instead of stopping the run, also 900 m from the origin; `summary.md` and the run line count such steps. No run that finished before changes by a byte.
- A cord come off its wrap is drawn as one straight line, and where the solver's length differs from the drawn line the hover states the difference.
- The wheel zooms 0.95 a notch on every screen, reading its delta by mode (it jumped to its zoom bound at a device pixel ratio under 1). "+" zooms a tenth a press.
- The grid square is a round length (1, 2 or 5 x 10^n) about a tenth of the model. A reload keeps hidden bodies, the projection and the camera.
- An address the server does not have is a page linking back to the viewer (under `/api` the JSON 404 stands).
- Mesh decimation is about twice as fast with the same output meshes.
- The release binary has no size budget any more.
- No golden output byte or frozen viewer response moved, and no scene without a `parent` changes by a byte.

### Fixed

- `involve serve` no longer stops when a connection takes its last free file descriptor; the connection is closed and the server goes on.
- A chained body's `com` in `/api/run` is the scene's (a chain whose drives start away from 0 had its meshes drawn off their joints).
- A body at opacity 0 is no longer picked or snapped to; an event chosen while its frame loads is marked only once that frame is shown; the track's event marks no longer sit inside its slider (an accessibility fault).
- The design check's stroke lays routes in steps of at most an eighth of a turn of a chained body's summed turn.
- PNG sizes offered stay under Chromium's drawing-buffer budget; on a one-frame run Loop and Pin are disabled.

### Known limits

- A joint in a chain may have a drag but not a `mu` (refused by name). A slide on the world whose friction entry names a chained body is refused by name.

## 1.1.0 - the viewer batch (tag `involve-v1.1.0`, 2026-11-13)

The viewer is made general, accessible and themed. Every run's numbers are 1.0.0's: no output byte or frozen viewer response moved, but the trajectory's meta and a container's manifest now name 1.1.0.

### Added

- Cords drawn as rope: an arc round each wrap, every turn wound on a drum (turning, paying out and taking up), a fillet at a via on an edge or rim guide, a corner at a via without one. The drawn length is the solver's within 0.1 % on every frame. Turns on a drum carry no tension and have their own "stored" colour; the tooltip names the place ("wound on Drum, turn 3 of 7").
- A file tree in place of the run drop-down: the server's roots, folders, runs, scenes and containers (`.isim`, `.iscene`), with a filter, refresh, keyboard navigation, and unreadable items greyed with the reason on hover.
- A general section tool: the plane is placed by a world axis, a body's joint axis or the view direction, contains or is normal to that axis, can be carried by its body, and can cut the cords too.
- A body's read-out on click, tap or Enter: travel or angle, speed, drive force or torque, and stop forces at the frame shown. One quantity plots over the run under the timeline, sharing the playhead.
- Standard views along each world axis, the world's axes and gravity drawn in a corner, and the grid's square in the legend.
- Light and dark themes (the default follows the system or the VS Code editor) and a settings panel remembered in the browser: typeface, text size, figures, units and digits of lengths (mm, m, in), forces (N, lbf) and times (s, ms), playback speed, cable width, mesh detail, edges, up axis, grid and motion.
- An event's values named and in units in its row ("tension 13.2 N, limit 11.1 N"); a cord's row gives its overload limit (break load over safety factor) and its tension plot draws that limit.
- New endpoints and parameters: `/api/nodes` (each cord's nodes in their bodies' frames), `/api/nodes?bends=1`, `/api/turns` (each wrap's angle and each drum's wound length a frame) and `/api/turns?joints=1` (drives and stop forces from `tendon.npz`). `/api/status` also gives the `commit`.

### Changed

- A tendon scene opened alone lists and draws its cords; a body with no mesh is drawn from its scene (wraps and drums as see-through cylinders, ends as knots, holes as rings, moving bodies as markers).
- Keyboard and touch: Tab follows the page order, the 3-D view takes focus and its keys orbit, pan and zoom, the track is a keyboard slider (arrows, Page Up/Down, Home, End), every control has a focus ring, and AA contrast holds in both themes. Controls are 32 px tall on a touch screen.
- The wheel and a pinch zoom toward the point under the pointer. The zoom is bounded both ways and a cord is never drawn under 3 px across.
- Floating-point residue reads 0 in the read-out and plot; times and angles drop trailing zeros; units in the plot follow a change of settings.
- The address follows playback, Back and Forward move between runs, and frames or meshes that failed because the server was away are asked for again.

### Fixed

- `involve check` refuses a moving tendon body with no mass or inertia about its axis, with `involve run`'s words.
- The route monitor no longer calls a point outside a mesh's bounding box inside (a false `route_through_body`).
- A garbled `frame=` opens frame 0 (it hung the page); an empty `?run=` opens nothing; a malformed run id says so.
- A GPU grid leaked at every framing, and other smaller viewer faults (stale tooltips, clipped names at 360 px, the info panel counting hidden bodies).
- `docs/scene-format.md` says a drum's `wound` is an angle in rad and what the tendon mode takes for a left-out `com` and `inertia`.

## 1.0.0 - v1 (tag `involve-v1.0.0`, 2026-11-11)

Involve as a program of its own: download one file, run the examples, open the result in a browser. The physics is 0.2.0's bit for bit: on x86-64 Linux every golden output file is 0.2.0's byte for byte, except the version the trajectory's meta names (`"involve": "1.0.0"`).

### Added

- Binaries: one file per platform, Linux x86-64 and arm64 (static, any distribution, no library needed), macOS arm64 and Windows x86-64, with `SHA256SUMS` and `involve-1.0.0-examples.tar.gz` (five small scenes, 1-47 KB). The solver runs on the CPU everywhere; static Linux binaries report `gpu: none (static build, no probe)`.
- One file per scene and per run: `.iscene` (a scene and its meshes) and `.isim` (a run: its scene and outputs, or a refusal), zip archives with an `involve.json` manifest. `involve run x.iscene` writes `x.isim` beside it (`--out x.isim` or `--out DIR` elsewhere). New commands `involve pack`, `unpack` and `view` (serves one file and opens the browser). `involve check` and `involve serve --root` take containers.
- A VS Code extension (`vscode/`) opens both kinds of file in the viewer.
- Involve's own design check, `involve check`: it lays the routes at rest and along the drives' stroke without solving and prints findings (REFUSE or WARN, class, region, time, reason, adjustment) in nine classes, including cord clearance to every part, bend radius, wrap and via angles, capstan ratio, drum capacity, stops, and plausible values and units. `--json` gives a document. It is opt-in for `involve run` (`--design` or the scene's `design_check: true`), where a REFUSE stops the run before the solve (exit 2); it never changes a run's outputs. `acknowledged` patterns on `class:region` turn a finding into a note. New optional cable field `min_bend_radius`.
- Run controls: a progress line on a terminal (`-q`, `--progress`); caps `--max-steps`, `--max-wall`, `--max-memory` (default 4G) and `--max-frames` (default 10^8, at most 2^32 - 1), each refusal naming its flag and checked before the run starts; `--dry-run` prints the memory estimate; `--duration` takes (0, 3600] s.
- `involve help [COMMAND]` and `--help` / `-h` on every command, each flag with what it does, its default and why; `involve version --json`.
- `docs/scene-format.md` (every field, its default, its bounds and every rule, generated from the reader's own tables), `docs/outputs.md` and a quick start in the README.
- The viewer's `--decimate-jobs N` (default half the cores) and `/api/status`.

### Changed

- Exit statuses a script can act on: 0 done, 1 stopped, 2 refused to start, 64 usage, 65 invalid input, 69 this CPU, 70 a bug (with a report saying where to send it), 74 I/O, 130 a second interrupt. A scene that is not valid and an unreadable or unwritable file were exit 1 before.
- The x86-64 binary needs an x86-64-v3 CPU (AVX2 and FMA: Intel Haswell, AMD Excavator, 2013-2015, or later). On an older CPU it stops with exit 69, naming what the CPU lacks and the build command for it: `RUSTFLAGS="-C target-cpu=x86-64-v2" cargo build --release` (the same bits on a CPU with FMA, within the stated tolerances without it, about 2x slower).
- Inputs are refused at load by name with exit 65, naming the file and the field: every number must be finite, each quantity within its documented range, at least one body, unique names, known bodies and no joint cycle. A mesh that is not an STL, has no facets, has a coordinate that is not finite or past 1e6, or claims more than 1e7 facets is refused by name.
- The start checks judge each guide against its own mesh's tessellation, with a coverage rule (`guide_uncovered` warns, a guide off its mesh is refused), so a scene that is right runs without `--no-check`. A guide far off a coarse mesh is no longer resampled at millions of points (`guide_not_resampled`, capped at 2^22).
- Runs fail well. Every output file is written to `NAME.part`, synced and renamed, so a kill or a full disk leaves no half file; a disk full or an unwritable target is a message with the path and exit 74. The output folder must be new or empty and an `.isim` must not exist, unless `--force`, which replaces only Involve's files. Ctrl-C or SIGTERM finishes the step, writes every file and marks `summary.md` `stopped: interrupted at t = ...` (exit 1); a second one stops at once (130).
- A panic prints a bug report and exits 70; the viewer answers a request that panics with 500 and keeps serving.
- The viewer is bounded: loopback only; oversized requests refused (414, 431, 400); slow or idle connections closed on time limits; at most 256 connections; 30 s per answer (503 with `Retry-After`); decimations queued and bounded (300 s each). The disk mesh cache is written atomically and verified by SHA-256 on every read. SIGTERM or Ctrl-C stops the server gracefully (exit 0; a second signal 130). An unreadable run is shown as an error page with the reason. `serve` refuses a root that does not exist.
- The viewer reads npz files other tools wrote (including an `L` suffix in a shape). A bad `events.csv` row is a 422 naming the row; an HTTP/2.0 request line no longer hangs its connection.
- Performance target: the time from starting `involve serve` to a run's first frame chunk is held under 0.2 s.
- Involve is licensed Apache-2.0.

### Known limits

- The macOS, Windows and native arm64 binaries are built and checked only by CI, which had not yet run at release. Windows' console Ctrl-C is untested.
- A thread the system refuses to create crashes the viewer (exit 70).
- A CPU or hypervisor that misreports its features gets an illegal instruction.
- Not in v1: the particle solver, contact, and live streaming into the viewer.

## 0.2.0 - phase R (tag `involve-v0.2.0`)

The first release of the tendon mode: one binary that reads a scene, runs it with an implicit solver, checks it, writes its outputs and serves a web viewer.

### Added

- `involve version`, with a GPU probe.
- The scene format: JSON versions 1 to 3, STL meshes and guides.
- Geometry and exact mesh queries.
- The model and the implicit step: backward Euler with semi-smooth Newton; the capstan law at wraps and vias; drums; stops; slide friction; motors; the no-back; and an energy record.
- `involve run` and `involve check`, with the start checks and the route and load monitors. A run writes `trajectory.npz`, `tendon.npz`, `events.csv` and `summary.md`.
- The dense algebra uses OpenBLAS's LU kernels. A telescoping blade mechanism runs end to end as the reference test scene.
- `involve serve`: the viewer's server with the web app built into the binary.
- Several runs side by side with `--jobs`.
- Static Linux binaries (glibc, since musl's libm differs in the last bits), built reproducibly from a tag by `tools/release.sh`.
