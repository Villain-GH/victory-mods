# gimzzy

First person and the speedometer for the GIMZZY build of larp. GPL-3.0-or-later, like larp and the GIMZZY build.

The GIMZZY build is a third-party Windows package of larp: a folder with `bin\larp.exe`, launcher scripts (`play.cmd`, `configure.cmd`, `bin\launch.ps1`), an `options.ini`, and the program's source in a folder named `gimzzy-larp-src`. Its base is the same larp lineage as larp-linux. This repository has no part in it other than the two patches here. The first-person and speedometer features were written for the VIctory fork first; the larp and GIMZZY versions are ports. See [`../larp/`](../larp/) for what the features do.

| patch | applies to | what |
| --- | --- | --- |
| `0001-first-person-and-speedometer-for-gimzzy-larp-src.patch` | the root of `gimzzy-larp-src` | First person (`LARP_FIRST_PERSON=1`), the speedometer (`LARP_SPEEDOMETER=mph\|kmh\|1`, also `LARP_SPEEDOMETER_SCALE`, `LARP_SPEEDOMETER_DEMO=1`, `LARP_SPEEDOMETER_LAYOUT=dial\|man6`) and the AMD view heap fix (`LARP_VIEW_HEAP=uncapped` keeps the larger heap). |
| `0002-package-launch-script-and-options.patch` | the root of the unpacked package folder | Changes `bin/launch.ps1`, `options.ini`, `README.txt` and `CHANGES.txt`: two new `options.ini` keys that set the switches above, and a note in both text files that the package is modified. |

## Source patch (0001)

`0001` is one git-style diff. It is not a mailbox, so use `git apply`, not `git am`. Run it from the root of `gimzzy-larp-src` (the folder with `Cargo.toml`). The source folder does not have to be a git repository:

    cd /path/to/gimzzy-larp-src
    git apply --check /path/to/victory-mods/gimzzy/0001-first-person-and-speedometer-for-gimzzy-larp-src.patch
    git apply /path/to/victory-mods/gimzzy/0001-first-person-and-speedometer-for-gimzzy-larp-src.patch

`patch -p1 < 0001-...patch` from the same folder is the other way. The `--check` line was run against an unpacked copy of the source and passed.

### Build

From the source's own README: Windows 10 or 11 x64, Rust (the version is pinned in `rust-toolchain.toml`), a C++17 compiler, and `dxc` (the one the `DXC` variable names, else the newest of the Windows Kits, else `dxc` on the path). The replacement-shader step needs `dxc`. Then, from the source root:

    cargo build --release -p larp

The result is `target\release\larp.exe`.

### Install into the package

The package's `bin\larp.exe` is the program that `bin\launch.ps1` starts. Close the game, keep a copy of the old file, and copy `target\release\larp.exe` over `bin\larp.exe` in the unpacked package folder.

## Package patch (0002)

It is a plain unified diff against the package root (the folder with `options.ini`, `README.txt`, `CHANGES.txt` and `bin\`), not against the source. The files must be the unmodified ones of the package. Either of these works from the package root:

    git apply /path/to/victory-mods/gimzzy/0002-package-launch-script-and-options.patch
    patch -p1 < /path/to/victory-mods/gimzzy/0002-package-launch-script-and-options.patch

A dry run against copies of those four files (taken from the source tree: `package-bin/launch.ps1`, `options.ini`, `PACKAGE-README.txt` as `README.txt`, and `CHANGES.txt`) passed with both `git apply --check` and `patch --dry-run`. It was not run on a real downloaded package.

### New options.ini keys

`bin\launch.ps1` rejects keys it does not know, so the patch adds both keys to its list, with a check on the value. Both default to on when a key is left out of the file.

- `first_person = on` or `off`. `on` sets `LARP_FIRST_PERSON=1`: the game's View button gets a fourth step, first person.
- `speedometer = mph`, `kmh` or `off`. Anything but `off` sets `LARP_SPEEDOMETER` to that value. The speedometer shows when you drive.

Any other value stops the launch with a message naming the file and the key. The launcher already clears every `LARP_*` variable of your shell, so these two keys are the way to set the switches. The patched `options.ini` explains both keys in its own comments.

`0001` and `0002` belong together: `0002` alone sets switches that an unpatched `larp.exe` ignores.

larp-villain (linked from the top-level README) has GIMZZY's audio, water, mouse and keyboard and Streamline parts together with these features in one tree, if you would rather build from source than patch the package.

## License note

GIMZZY's license (`COPYRIGHT-GIMZZY.txt` in the package and source) adds a term under section 7(b) of the GPL: the author attribution "GIMZZY" must be preserved in the material GIMZZY added and in the notices it displays (the window title, the "GIMZZY build" line of the F10 menu and the log, and that file), and modified versions must say that they are modified. These patches leave those notices as they were. `0002` adds a line to `README.txt` and a section to `CHANGES.txt` saying that the package is modified. Keep them if you pass the package on. `CHANGES.txt` says the program is the GIMZZY source plus these changes, in a file called `gimzzy-mods.patch`; if you pass a package on, ship `0001` under that name next to the source.

## Status

Built, and started under Proton on AMD (RADV) with the patched vkd3d-proton (the `larp/` set's `patches/`, prebuilt DLLs in the larp-villain release). With it the playable character's face and the phone audio work. Without it, on AMD, the face is slack and twitchy: run with the patched `d3d12.dll` and `d3d12core.dll` next to `larp.exe`, `VKD3D_FORCE_WAVE32=1` and `VKD3D_CONFIG=dxr11,no_descriptor_heap`. In the GIMZZY source tree, `cargo build --release -p larp` succeeds with `0001` applied, and the dial and speedometer unit tests pass. First person and the speedometer in this patched build have not been checked on screen.
