# gimzzy

First person, the speedometer and the Manual 6 gearbox for the GIMZZY build of larp, version **4.0.4**. GPL-3.0-or-later, like larp and the GIMZZY build.

The GIMZZY build is a third-party Windows package of larp. These are three patches for its source, `GimzzyLarpV4.0.4-Src.zip` (the folder with `Cargo.toml`, `apps\`, `crates\`). Patches for the older 2.0.0 source and its package are in [`2.0.0/`](2.0.0/).

| patch | what |
| --- | --- |
| `0001-first-person-as-View-s-fourth-step-and-phone-call-focus.patch` | First person as View's fourth step (`LARP_FIRST_PERSON=1`): the game's own toggle is asked for after the farthest camera. View also works in a place where the game forces a view (the apartment). A phone call in first person no longer blurs the world (the game pulls its depth of field to about 12 cm with the phone at the face). While this is on, GIMZZY's own first-person view (the `first_person` option, F6) is switched off, as both would write the game's view mode. |
| `0002-speedometer.patch` | The speedometer: a round dial with RPM, gear, speed, and NOS and fuel (or charge) bars, drawn over the game while you are in a vehicle (`LARP_SPEEDOMETER=mph\|kmh\|1`; also `LARP_SPEEDOMETER_SCALE`, `LARP_SPEEDOMETER_LAYOUT=dial\|man6`, `LARP_SPEEDOMETER_DEMO=1`). |
| `0003-manual-6.patch` | Manual 6, a manual gearbox from [jackonick/Manual-6](https://github.com/jackonick/Manual-6) (GPL-3.0), for a pad: B+X together switch manual and automatic, B tap shifts up, X tap down. The speedometer shows the gear and revs. Needs `0002`. Installed unless `LARP_MANUAL=0`; `LARP_MANUAL=1` starts in manual. |

Apply them in order. Each is one plain diff (not a mailbox): use `git apply`, from the root of the source folder, which does not have to be a git repository:

    cd /path/to/gimzzy-larp-src
    for p in 0001 0002 0003; do git apply --check /path/to/victory-mods/gimzzy/$p-*.patch && git apply /path/to/victory-mods/gimzzy/$p-*.patch; done

The patches were made against the files as the zip has them, line endings included (many are CRLF), so they apply to an unpacked zip as it is. If you changed the line endings, add `--ignore-whitespace`. `0001` alone, or `0001` and `0002`, also work; `0003` needs `0002`.

## Build and install

From the source's own README: Windows 10 or 11 x64, Rust (the version is pinned in `rust-toolchain.toml`), a C++17 compiler, and `dxc`:

    cargo build --release -p larp

The result is `target\release\larp.exe`. In the unpacked package, close the game, keep a copy of `bin\larp.exe`, and copy the new file over it.

## Switches

The package's launcher clears the `LARP_*` variables of your shell. Put the switches you want in `bin\extra-env.txt` of the package, one `NAME=value` per line (the 3.0.0 package has that file; check yours does):

    LARP_FIRST_PERSON=1
    LARP_SPEEDOMETER=mph

First person and the speedometer are off until you set them. Manual 6 is on unless `LARP_MANUAL=0`.

## License note

GIMZZY's license (`COPYRIGHT-GIMZZY.txt` in the package and source) adds a term under section 7(b) of the GPL: the author attribution "GIMZZY" must be preserved in the material GIMZZY added and in the notices it displays (the window title, the "GIMZZY build" line of the F10 menu and the log, and that file), and modified versions must say that they are modified. These patches leave those notices as they were. If you pass a modified package on, say in its `README.txt` and `CHANGES.txt` that it is modified, and ship these patches with it.

## Status

Applied in order to the unmodified 4.0.4 source from the zip: it compiles after each patch, a release build links, and the loader's and the first-person tests pass. The same code ran in the maintainer's own tree on 4.0.4 (first person, the apartment fix, the phone-call focus fix, the speedometer and Manual 6), played under Proton on AMD (RADV) with a patched vkd3d-proton. The patched stock 4.0.4 without the maintainer's other changes (AMD fixes) has not been played. The phone-call fix and the hook check the game's bytes and do nothing on a build of the game other than the one they were made for.

Known: in first person the camera is limited in pitch while on the phone (the game's own half-finished first-person camera); not changed here.
