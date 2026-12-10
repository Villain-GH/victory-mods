# mods

The four mods as plain source, for any larp-family layer (the VIctory fork, larp-linux, the GIMZZY build and others built from the same source). GPL-3.0-or-later.

| folder | what | switch |
| --- | --- | --- |
| [`first-person/`](first-person/) | First person as View's fourth step; View also works where the game forces a view (the apartment); a phone call is kept in focus (phone at the face, and held out on speaker; reading texts is left as the game has it) | `LARP_FIRST_PERSON=1` |
| [`driving-camera/`](driving-camera/) | The first-person driving camera, by Stygia (fp-drivecam): head movement from braking, acceleration, cornering, bumps, impacts and landings, look-ahead into turns, drift slip, horizon levelling and leaning on bikes, quads, boats and aircraft | on once installed; `LARP_FP_DRIVECAM=0` off; settings in `fp-drivecam.ini` beside the exe |
| [`speedometer/`](speedometer/) | A round dial with RPM, gear, speed, and NOS and fuel (or charge) bars, drawn over the game in a vehicle | `LARP_SPEEDOMETER=mph\|kmh\|1` (also `_SCALE`, `_LAYOUT=dial\|man6`) |
| [`manual-6/`](manual-6/) | The manual gearbox by jackonick, with its **clutch** (hold LB in manual: no torque to the wheels, the engine revs freely) | on unless `LARP_MANUAL=0`; `LARP_MANUAL=1` starts in manual; `LARP_MANUAL_CLUTCH=<button>\|off`; `LARP_MANUAL_KEYS=up,down` |

## What is in each folder

- `files/`: the new source files, with the path they take in the source tree (`crates/<crate>/src/...`). Copy them in.
- `integration.patch`: the small edits to files the layer already has (module lines, a call in `run.rs`, the speedometer's overlay changes, a call in the pad code). It is a plain diff; apply it with `git apply` from the source root, or make the same edits by hand where the context differs. The patches were cut from the GIMZZY 4.5.1 source, so the context lines are from there.

Order: `first-person` and `driving-camera` stand alone. `speedometer` stands alone. `manual-6` publishes the gear and revs to the speedometer (`larp_gpu::gearbox_shown`, which the speedometer's integration adds) and uses the driving camera's vehicle check for its optional in-vehicle test; without those two, leave out the `gearbox_shown` block and the `set_in_vehicle` call.

In `first-person/integration.patch`, the edit to `crates/larp-hle/src/firstperson.rs` and the `disable()` call in `run.rs` are only for a layer that has a first-person view of its own (the GIMZZY build); leave them out on any other.

Each hook checks the game's bytes (build 1.0.2.1) before it writes and does nothing on any other build.

## Credits

- **Villain-GH** (the maintainer): first person (View's fourth step, the apartment fix), the fix for blurry phone calls (at the face and held out on speaker), and the speedometer.
- **Stygia**: the first-person driving camera and all its updates and fixes ([fp-drivecam](https://github.com/reqlay/fp-drivecam), MIT, updated to its v0.5.0: brake-to-stop suspension rebound, side-slope camber leveling, a wheelie side-peek scaled to the bike's chassis), reimplemented here with Stygia's permission. Its licence is `files/crates/larp-loader/src/drivecam/LICENSE-fp-drivecam`.
- **jackonick**: Manual 6 ([jackonick/Manual-6](https://github.com/jackonick/Manual-6)), including the clutch, the in-vehicle check and the gauge hook of its 2026-12-06 version. It supplies the gear and RPM the speedometer shows.
- The VIctory fork, whose call hooks Manual 6 and the first-person hook build on.

## Status

Each mod's files were cut from a tree that compiles and links on the GIMZZY 4.5.1 source (the four applied together to the unmodified source, and built). The first-person hook, the apartment fix, the phone-call focus, the speedometer and Manual 6 without the clutch were played on 4.0.4 under Proton on AMD (RADV). The driving camera, the clutch and the speaker-phone focus band have not been played yet.

Known: in first person the camera is limited in pitch while on the phone (the game's own first-person camera), and at an ATM the camera stays in first person. Neither is changed here.
