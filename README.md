# victory-mods

Two drop-in patch sets for the VIctory Linux fork (coasting-villain). GPL-3.0 like the fork.

![First person, with the speedometer and fuel gauge bottom right](docs/first-person-speedometer.png)

![Third person, same HUD](docs/third-person-speedometer.png)

Apply from the fork's source root, on any branch of the fork:

    /path/to/victory-mods/apply.sh                 # both sets
    /path/to/victory-mods/apply.sh first-person    # or: speedometer

Each set applies on its own; both together also apply. The script skips a set the branch already has, skips the speedometer's `VICTORY_PANEL_SCALE` patch if the branch already has the panel scale, and uses `git am -3`. If a set does not apply it aborts and leaves the tree as it was. Build as usual (`./build.sh`).

Checked with `git am` and `cargo check` on `villain` (`2d74bc1`), `upstream-base`, `stack/play`, `exp/panel-scale`; not gameplay-tested on any but `villain`. The patches carry one line of context, so they tolerate drift in the surrounding code. Plain `git am first-person/*.patch speedometer/*.patch` works on `villain` itself.

## first-person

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
