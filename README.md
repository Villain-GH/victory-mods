# victory-mods

<p align="center"><img src="docs/speedometer-dial.png" alt="The speedometer dial: rev scale, gear, speed, and the NOS and fuel bars around its left side" width="420"></p>

Drop-in patch sets for the VIctory Linux fork (coasting-villain), larp-linux and the GIMZZY build of larp. GPL-3.0 like the fork.

The first-person and speedometer features were written for the VIctory fork first. Ports to other builds of the same lineage:

- A full larp build with all of these (and more) already applied, with ready-to-run releases: [larp-villain](https://github.com/Villain-GH/larp-villain). Use it instead of the patch sets if you want the whole thing.
- larp-linux users: [`larp/`](larp/): first person (now also for a view the game forces, and without the phone-call blur) and the speedometer.
- The third-party GIMZZY build of larp (Windows), now **4.5.1**: [`gimzzy/`](gimzzy/): the full package as four patches for its source: first person, the first-person driving camera, the speedometer and Manual 6 with its clutch. The patches for 4.0.4 are kept in [`gimzzy/4.0.4/`](gimzzy/4.0.4/), for the older 2.0.0 in [`gimzzy/2.0.0/`](gimzzy/2.0.0/).

## New in 0.4.0

The GIMZZY set is now released as one full package for **4.5.1**: first person, the first-person driving camera, the speedometer and Manual 6.

- **First-person driving camera, by Stygia** ([fp-drivecam](https://github.com/reqlay/fp-drivecam)): in first person in a vehicle the camera moves with the car. Braking, acceleration, cornering, road bumps, impacts and landings move the head; there is look-ahead into turns, drift slip, a levelled or leaned horizon on bikes, quads and boats, and G-load and horizon stabilisation in planes and helicopters. It is `gimzzy/0003`, reimplemented with Stygia's permission; settings in `fp-drivecam.ini` next to `larp.exe`, `LARP_FP_DRIVECAM=0` leaves it out.
- **Manual 6 clutch (new):** in manual, hold **LB** to disengage the drive: the engine revs freely and no torque reaches the wheels. `LARP_MANUAL_CLUTCH=<button>` picks another button and `off` removes the clutch. Manual 6 is brought up to jackonick's 2026-12-06 version, which also makes it act only while you sit in a vehicle (shift taps were taken on foot beside a parked car).
- **First person, speaker phone:** a call held out on speaker (the phone at 30 to 40 cm) blurred the world too; it is now kept in focus. Reading texts is left as the game has it.
- **GIMZZY 4.5.1:** the `gimzzy/` set is rebuilt for 4.5.1, in four patches (`0001` first person, `0002` speedometer, `0003` driving camera, `0004` Manual 6). The 4.0.4 set moved to `gimzzy/4.0.4/`.

Not changed: in first person the camera is still limited in pitch while on the phone, and at an ATM the camera stays in first person. The VIctory fork and larp-linux sets are not changed in this release.

## Earlier: 0.3.0

- **First person, phone calls:** with the phone at the face in first person the game pulled its depth of field to about 12 cm and blurred the whole world. It is now kept in focus (third person was never affected). In `larp/` as `0005`, in `gimzzy/` inside `0001`.
- **First person, the apartment:** View did nothing in a place where the game forces a view; it now enters and leaves first person there too (`larp/` `0004`, `gimzzy/` `0001`).
- **GIMZZY 4.0.4:** the `gimzzy/` set is rebuilt for 4.0.4 (first person, speedometer and Manual 6 as three patches). GIMZZY 4.0.4 has a first-person view of its own (the `first_person` option, F6); while ours is on, that one is switched off, as both write the game's view mode.
- A new first-person screenshot.

Not changed: in first person the camera is still limited in pitch while on the phone.

## Build and install

| you run | directory | read |
| --- | --- | --- |
| the VIctory Linux fork (coasting-villain) | `first-person/`, `speedometer/`, `manual-6/` | this file, below |
| larp-linux | `larp/` | [`larp/README.md`](larp/README.md) |
| the GIMZZY build of larp (4.5.1) | `gimzzy/` | [`gimzzy/README.md`](gimzzy/README.md) |

### VIctory fork

Prerequisites: a checkout of the fork with its build set up as its own README describes (`./setup.sh` once, which checks for `git`, `cargo`, `rustup`, `clang-cl`, `lld-link` and the other build tools and fetches the Windows SDK headers).

1. Apply, from the fork's source root: `/path/to/victory-mods/apply.sh [first-person|speedometer|manual-6|all]`. `all` (the default) applies first-person and manual-6, and manual-6 pulls in the speedometer set first.
2. Build: `./build.sh` in the fork's root. It builds the release `victory.exe` at `target/x86_64-pc-windows-msvc/release/victory.exe`. `./run.sh` picks that file up by itself (or the `diag` build if there is no release build), so there is nothing to copy.
3. Switch the mods on with the `VICTORY_*` variables named below. `run.sh` removes `VICTORY_*` variables inherited from your shell, so give them either on the command line, `./run.sh play VICTORY_FIRST_PERSON=1 VICTORY_SPEEDOMETER=mph`, or as `VICTORY_FIRST_PERSON=1` lines in the fork's `run.conf`.

Apply from the fork's source root, on any branch of the fork:

    /path/to/victory-mods/apply.sh                 # all three sets
    /path/to/victory-mods/apply.sh first-person    # or: speedometer, manual-6

Each set applies on its own; both together also apply. The script skips a set the branch already has, skips the speedometer's `VICTORY_PANEL_SCALE` patch if the branch already has the panel scale, and uses `git am -3`. If a set does not apply it aborts and leaves the tree as it was. Build as usual (`./build.sh`).

Checked with `git am` and `cargo check` on `villain` (`2d74bc1`), `upstream-base`, `stack/play`, `exp/panel-scale`; not gameplay-tested on any but `villain`. The patches carry one line of context, so they tolerate drift in the surrounding code. Plain `git am first-person/*.patch speedometer/*.patch` works on `villain` itself.

## first-person

![First person from inside a car, the speedometer dial bottom right](docs/first-person.jpg)

Switch: `VICTORY_FIRST_PERSON=1` (off by default).

Adds first person as View's fourth step. Hooks the title's own toggle action `0x5596a781`: a call at title `+0x42242de` is patched to a stub that asks the title first, then View (`0xbd4a4d8d`, `0xb36375c2`) with guards. The patch checks an FNV hash of title `+0x42240e0..+0x42242e3` and refuses to apply on a different title build.

Tested (user play, 2026-11-30): on foot and in a vehicle, phone (stays first person), pause. Leaving the mirror exits first person (the game's own behavior).

## speedometer

Switch: `VICTORY_SPEEDOMETER=1|mph|kmh`.

Round dial, D/R/P disc, digits and units, NOS bar (cars with NOS only), fuel/battery bar. Shown aboard a vehicle.

The dial layout (see the picture at the top) has the NOS and fuel levels as two rounded bars that curve round the dial's left side: NOS on the inner track, fuel (or charge in electric cars) on the outer one, each lit from its lower end, with the pump or bolt icon, a gas-bottle icon and the percentages under them (`0013`). Manual 6's box layout keeps the older round gauges. Title globals are read live (offsets relative to the title image base): aboard `+0x85687f7`, speed `+0x9e2a960`, heading `+0x8568800`, NOS `+0x74dfc8c`, fuel `+0x74dfc80`.

Notes:
- `0001` is a prerequisite pulled from the fork: the performance panel is drawn 1.5x by default. `VICTORY_PANEL_SCALE=1` restores the old size.
- `0010` and `0011` add the round NOS and fuel gauges; `0013` replaces them, in the dial layout, with the bars.
- `0012` adds a brake/reverse flag in `gameinput.rs` so R shows only when going backward with brake held.
- Speed readout matches the in-game speedometer on the mobility scooter.

Checked for `0013`: `git am` of the whole chain on the `villain` branch, `cargo test` for the speedometer tests (the shader compile tests included) and a `cargo build`. Not checked on screen in the game: the picture at the top was drawn from the larp implementation of the same design.

Known issue: the fuel gauge sometimes shows a gas gauge in electric cars (the engine byte is 6 there, not 4).

## manual-6

Manual gearbox from [jackonick/Manual-6](https://github.com/jackonick/Manual-6) (GPL-3.0), plus the speedometer reading its gear and revs. Needs the speedometer set; `apply.sh manual-6` applies that first. Pad only.

The mod drives the game's own gearbox: it holds the gear you pick inside the game's allowed range, so shift time, torque cut and limiter stay native. Only the player's car is touched.

- B+X together: manual or automatic. B tap: up. X tap: down (holding either gives the game its own action back). `VICTORY_MANUAL=1` starts in manual, `VICTORY_MANUAL=0` leaves the mod out. Other variables: see Manual-6's README (`VICTORY_MANUAL_KEYS`, `VICTORY_MANUAL_LOG`).
- Layout: by default the speedometer is Manual 6's own box (`VICTORY_SPEEDOMETER_LAYOUT=man6`): gear big on the left, MANUAL or AUTO and rpm on the right, the speed in mph or km/h below (the original shows rpm only), and a rev bar along the bottom (green, gold from 80% of the engine's top speed, red from 92%); the whole box goes red when a downshift is refused. `VICTORY_SPEEDOMETER_LAYOUT=dial` keeps the round dial. The box keeps the old round NOS and fuel gauges, not the bars.
- Dial layout: the centre disc shows the car's own gear (R, 1 to n; P standing still in automatic) with MANUAL or AUTO above it, and flashes red when a downshift is refused. `VICTORY_SPEEDOMETER_GAUGE=rpm` turns the dial into a rev counter (red from the engine's top speed); the default is speed in mph or km/h. the NOS and fuel bars are the same as in the plain dial layout.
- Cars without a readable gearbox (electric, bicycle, train) show speed and the old D/R/P guess.
- The hook checks the game function's bytes and does nothing on a title build other than 1.0.2.1.

Checked: `cargo check`, Manual-6's 12 tests, the speedometer tests (both shaders compile). The two patches were regenerated on top of speedometer `0013` (same subjects). Not gameplay-tested; the box's text positions are untested on screen.
