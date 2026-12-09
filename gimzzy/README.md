# gimzzy

The full package for the GIMZZY build of larp, version **4.5.1**: first person (with the phone-call and apartment fixes), the first-person driving camera, the speedometer and the Manual 6 gearbox with its clutch. GPL-3.0-or-later, like larp and the GIMZZY build. The set is released together: all four patches are applied in order.

The GIMZZY build is a third-party Windows package of larp. These are four patches for its source, `GimzzyLarp-v4.5.1.zip` (the folder `gimzzylarp` with `Cargo.toml`, `apps\`, `crates\`). Patches for 4.0.4 are in [`4.0.4/`](4.0.4/), for the older 2.0.0 source and its package in [`2.0.0/`](2.0.0/).

| patch | what |
| --- | --- |
| `0001-first-person-as-View-s-fourth-step-and-phone-call-focus.patch` | First person as View's fourth step (`LARP_FIRST_PERSON=1`): the game's own toggle is asked for after the farthest camera. View also works in a place where the game forces a view (the apartment). A phone call in first person no longer blurs the world: the game pulls its depth of field to about 12 cm with the phone at the face, and to 30 to 40 cm with the phone held out on speaker; both are kept in focus, and reading texts is left as the game has it. While this is on, GIMZZY's own first-person view (the `first_person` option, F6) is switched off, as both would write the game's view mode. |
| `0002-speedometer.patch` | The speedometer: a round dial with RPM, gear, speed, and NOS and fuel (or charge) bars, drawn over the game while you are in a vehicle (`LARP_SPEEDOMETER=mph\|kmh\|1`; also `LARP_SPEEDOMETER_SCALE`, `LARP_SPEEDOMETER_LAYOUT=dial\|man6`, `LARP_SPEEDOMETER_DEMO=1`). |
| `0003-fp-drivecam.patch` | **First-person driving camera**, by **Stygia** ([fp-drivecam](https://github.com/reqlay/fp-drivecam)), reimplemented here with Stygia's permission. In first person in a vehicle the camera gets head movement from braking, acceleration, cornering, road bumps, impacts and landings, look-ahead into turns and drift slip, a levelled or leaned horizon on bikes, quads and boats, and G-load, roll and horizon stabilisation in planes and helicopters. Always on in a vehicle; settings in `fp-drivecam.ini`, created next to `larp.exe` on first use and re-read while the game runs (`enabled = false` turns it off); `LARP_FP_DRIVECAM=0` leaves it out. The original's own "1/2, 2/2" camera-cycle prompt is not part of it (it patched the same View press as `0001`). Needs `0001`. |
| `0004-manual-6.patch` | Manual 6, a manual gearbox by **jackonick** ([jackonick/Manual-6](https://github.com/jackonick/Manual-6), GPL-3.0), for a pad: B+X together switch manual and automatic, B tap shifts up, X tap down. **New: the clutch.** In manual, holding **LB** is the clutch: no torque reaches the wheels, so the engine revs freely; the game does not see the LB press while you drive in manual (`LARP_MANUAL_CLUTCH=<button>` picks another button, `off` turns the clutch off). Also new: the mod now acts only while the player sits in a vehicle (the game's own state, read by `0003`), so shift taps are no longer taken on foot beside a parked car. The speedometer shows the gear and revs. Needs `0002` and `0003`. Installed unless `LARP_MANUAL=0`; `LARP_MANUAL=1` starts in manual. |

Apply them in order. Each is one plain diff (not a mailbox): use `git apply`, from the root of the source folder, which does not have to be a git repository:

    cd /path/to/gimzzy-larp-src
    for p in 0001 0002 0003 0004; do git apply --check /path/to/victory-mods/gimzzy/$p-*.patch && git apply /path/to/victory-mods/gimzzy/$p-*.patch; done

The patches were made against the files as the zip has them, line endings included (many are CRLF), so they apply to an unpacked zip as it is. If you changed the line endings, add `--ignore-whitespace`. `0001` alone, `0001` and `0002`, or `0001` to `0003` also work; `0003` needs `0001`, and `0004` needs `0002` and `0003`.

## Build and install

From the source's own README: Windows 10 or 11 x64, Rust (the version is pinned in `rust-toolchain.toml`), a C++17 compiler, and `dxc`:

    cargo build --release -p larp

The result is `target\release\larp.exe`. In the unpacked package, close the game, keep a copy of `bin\larp.exe`, and copy the new file over it.

## Switches

The package's launcher clears the `LARP_*` variables of your shell. Put the switches you want in `bin\extra-env.txt` of the package, one `NAME=value` per line (the 3.0.0 package has that file; check yours does):

    LARP_FIRST_PERSON=1
    LARP_SPEEDOMETER=mph

First person and the speedometer are off until you set them. The driving camera is on once `0003` is in (`LARP_FP_DRIVECAM=0` leaves it out), and Manual 6 is on unless `LARP_MANUAL=0`.

## License note

GIMZZY's license (`COPYRIGHT-GIMZZY.txt` in the package and source) adds a term under section 7(b) of the GPL: the author attribution "GIMZZY" must be preserved in the material GIMZZY added and in the notices it displays (the window title, the "GIMZZY build" line of the F10 menu and the log, and that file), and modified versions must say that they are modified. These patches leave those notices as they were. If you pass a modified package on, say in its `README.txt` and `CHANGES.txt` that it is modified, and ship these patches with it.

## Credits

- **Stygia**: the first-person driving camera (fp-drivecam).
- **jackonick**: Manual 6, including the clutch, the in-vehicle check and the gauge hook of its 2026-12-06 version.
- **GIMZZY**: the build these patches are for.

## Status

Applied in order to the unmodified 4.5.1 source from the zip: it compiles after the patches and a release build links. The same code, in the maintainer's own tree on 4.5.1, started and hooked under Proton on AMD (RADV) with a patched vkd3d-proton; the driving camera, the clutch and the speaker-phone focus band were not yet played at the time of writing. The apartment fix, the phone-call fix, the speedometer and Manual 6 (without the clutch) were played on 4.0.4. The hooks check the game's bytes and do nothing on a build of the game other than the one they were made for.

Known: in first person the camera is limited in pitch while on the phone (the game's own half-finished first-person camera); not changed here. At an ATM the camera stays in first person (not changed here).
