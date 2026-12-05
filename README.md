# victory-mods

<p align="center"><img src="docs/speedometer-dial.png" alt="The speedometer dial: rev scale, gear, speed, and the NOS and fuel bars around its left side" width="420"></p>

Three drop-in patch sets for the VIctory Linux fork (coasting-villain). GPL-3.0 like the fork.

larp-linux users: first person and the same speedometer, ported to larp, are in [`larp/`](larp/).

Apply from the fork's source root, on any branch of the fork:

    /path/to/victory-mods/apply.sh                 # both sets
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

Round dial, D/R/P disc, digits and units, NOS gauge (cars with NOS only), fuel/battery gauge. Shown aboard a vehicle. Title globals are read live (offsets relative to the title image base): aboard `+0x85687f7`, speed `+0x9e2a960`, heading `+0x8568800`, NOS `+0x74dfc8c`, fuel `+0x74dfc80`.

Notes:
- `0001` is a prerequisite pulled from the fork: the performance panel is drawn 1.5x by default. `VICTORY_PANEL_SCALE=1` restores the old size.
- `0012` adds a brake/reverse flag in `gameinput.rs` so R shows only when going backward with brake held.
- Speed readout matches the in-game speedometer on the mobility scooter.

Known issue: the fuel gauge sometimes shows a gas gauge in electric cars (the engine byte is 6 there, not 4).

## manual-6

Manual gearbox from [jackonick/Manual-6](https://github.com/jackonick/Manual-6) (GPL-3.0), plus the speedometer reading its gear and revs. Needs the speedometer set; `apply.sh manual-6` applies that first. Pad only.

The mod drives the game's own gearbox: it holds the gear you pick inside the game's allowed range, so shift time, torque cut and limiter stay native. Only the player's car is touched.

- B+X together: manual or automatic. B tap: up. X tap: down (holding either gives the game its own action back). `VICTORY_MANUAL=1` starts in manual, `VICTORY_MANUAL=0` leaves the mod out. Other variables: see Manual-6's README (`VICTORY_MANUAL_KEYS`, `VICTORY_MANUAL_LOG`).
- Layout: by default the speedometer is Manual 6's own box (`VICTORY_SPEEDOMETER_LAYOUT=man6`): gear big on the left, MANUAL or AUTO and rpm on the right, the speed in mph or km/h below (the original shows rpm only), and a rev bar along the bottom (green, gold from 80% of the engine's top speed, red from 92%); the whole box goes red when a downshift is refused. `VICTORY_SPEEDOMETER_LAYOUT=dial` keeps the round dial.
- Dial layout: the centre disc shows the car's own gear (R, 1 to n; P standing still in automatic) with MANUAL or AUTO above it, and flashes red when a downshift is refused. `VICTORY_SPEEDOMETER_GAUGE=rpm` turns the dial into a rev counter (red from the engine's top speed); the default is speed in mph or km/h. NOS and fuel gauges are unchanged.
- Cars without a readable gearbox (electric, bicycle, train) show speed and the old D/R/P guess.
- The hook checks the game function's bytes and does nothing on a title build other than 1.0.2.1.

Checked: `cargo check`, Manual-6's 12 tests, the speedometer tests (both shaders compile). Not gameplay-tested; the box's text positions are untested on screen.
