# larp

First person and the speedometer for [larp-linux](https://radicle.network/nodes/iris.radicle.network/rad:z2tadPKSM3uTodtWFW6Fxwco7aksS) (the larp Windows-compat layer, Linux fork), GPL-3.0 like larp.

Checked on `ca8e628` of larp-linux, with `git am` and a release build. `0004` and `0005` (version 0.3.0) were checked with `git am` on top of `0003`, `cargo check` of the workspace and the loader's tests; the same code was played in a GIMZZY 4.0.4 tree.

For a build with these already applied, plus mouse and keyboard, TV and phone call audio and more, see [larp-villain](https://github.com/Villain-GH/larp-villain). On AMD (RADV) run larp with the patched vkd3d-proton that larp-linux ships (`VKD3D_FORCE_WAVE32=1`); without it the playable character's face is slack and twitchy.

## Build and install

Prerequisites: a larp-linux checkout and the build tools its `README-LINUX.md` lists (a Rust toolchain with the `x86_64-pc-windows-msvc` target, `clang-cl`, `lld-link`, `llvm-lib`, an MSVC and Windows SDK sysroot, and `dxc`; `build.sh` can fetch the sysroot and `dxc` as that file describes).

1. Apply, from the root of the checkout, on `main`. `git am` makes commits, so git needs a user name and email set:

       git am /path/to/victory-mods/larp/*.patch

2. Build: `./build.sh` in the checkout. It cross-compiles `larp.exe` (the release profile by default; `target/x86_64-pc-windows-msvc/release/larp.exe`). `./build.sh --deploy /path/to/larp/bin` also installs it into the `bin/` of an extracted larp folder.
3. Install: `launch-linux.sh` runs `bin/larp.exe` when there is one, even if a newer build sits in `target/`. So either deploy as above, or copy the built file over `bin/larp.exe`, or run `./launch-linux.sh --rebuild`, which builds the source, replaces `bin/larp.exe` when there is one and starts that build.
4. Switch on: set `LARP_FIRST_PERSON=1` and `LARP_SPEEDOMETER=mph` (or `kmh` or `1`) in the process that starts `larp.exe`. Without them the patches change nothing, apart from the AMD heap fix of `0001`. Note: `launch-linux.sh` unsets every inherited `LARP_*` variable that it does not know and exports only its own list, so the two switches set in your shell do not reach the game through the stock launcher. Either add `export LARP_FIRST_PERSON=1` and `export LARP_SPEEDOMETER=mph` lines to the script after the loop that unsets the `LARP_*` variables, or start `larp.exe` another way. This comes from reading the script; it was not tried here.

| patch | what |
| --- | --- |
| `0001` | AMD: the host view heap is always the portable 1,000,000 views. The replacement shaders have that heap's slots built in; with the larger heap on RDNA the world came out black. `LARP_VIEW_HEAP=uncapped` keeps the larger one. |
| `0002` | First person as View's fourth step. Switch: `LARP_FIRST_PERSON=1` (off by default, off leaves the title untouched). |
| `0003` | Speedometer. Switch: `LARP_SPEEDOMETER=1\|mph\|kmh`. |
| `0004` | First person where the game forces a view (the apartment): View did nothing there; it now enters and leaves first person. Updates `0002`'s file. |
| `0005` | First person: a phone call keeps the world in focus. With the phone at the face the game pulls its depth of field to about 12 cm and blurs everything (third person is not affected); while that is so the focus is made far. Started with `LARP_FIRST_PERSON=1`. |

## speedometer

- Transparent round dial, drawn with per-pixel alpha over the game; about 12% of the output height, so it scales with the resolution (`LARP_SPEEDOMETER_SCALE=1.3` multiplies it).
- The speed is the large number below the dial. The needle is RPM where a gearbox is read, and the speed otherwise (electric cars, bikes, trains).
- Fuel (or battery charge) and NOS are rounded bars hugging the dial's left side, each with an icon and a percentage under the dial.
- Shown aboard a vehicle. `LARP_SPEEDOMETER_DEMO=1` shows it on foot with made-up values, to check the look.
- `LARP_SPEEDOMETER_LAYOUT=dial` (the default) is the dial above; `LARP_SPEEDOMETER_LAYOUT=man6` draws the Manual 6 box instead (gear big on the left, MANUAL or AUTO and the rpm on the right, the speed below, a rev bar along the bottom). Under the box come a NOS row and a fuel or battery row instead of the bars.
- The Manual 6 gearbox is not part of these patches; without it the dial has no gear reading.

Tested in play on AMD (RADV) under Proton; the patches build with a release build of larp-linux `ca8e628`.
