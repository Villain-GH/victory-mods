# larp

First person and the speedometer for [larp-linux](https://radicle.network/nodes/iris.radicle.network/rad:z2tadPKSM3uTodtWFW6Fxwco7aksS) (the larp Windows-compat layer, Linux fork), GPL-3.0 like larp.

![Dial, NOS and fuel bars, aboard a car](../docs/larp-dial-call.png)

Apply on `main` of larp-linux (checked on `ca8e628`, with `git am` and a release build):

    git am /path/to/victory-mods/larp/*.patch

| patch | what |
| --- | --- |
| `0001` | AMD: the host view heap is always the portable 1,000,000 views. The replacement shaders have that heap's slots built in; with the larger heap on RDNA the world came out black. `LARP_VIEW_HEAP=uncapped` keeps the larger one. |
| `0002` | First person as View's fourth step. Switch: `LARP_FIRST_PERSON=1` (off by default, off leaves the title untouched). |
| `0003` | Speedometer. Switch: `LARP_SPEEDOMETER=1\|mph\|kmh`. |

## speedometer

- Transparent round dial, drawn with per-pixel alpha over the game; about 12% of the output height, so it scales with the resolution (`LARP_SPEEDOMETER_SCALE=1.3` multiplies it).
- The speed is the large number below the dial. The needle is RPM where a gearbox is read, and the speed otherwise (electric cars, bikes, trains).
- Fuel (or battery charge) and NOS are rounded bars hugging the dial's left side, each with an icon and a percentage under the dial.
- Shown aboard a vehicle. `LARP_SPEEDOMETER_DEMO=1` shows it on foot with made-up values, to check the look.
- The Manual 6 gearbox is not part of these patches; without it the dial has no gear reading.

Tested in play on AMD (RADV) under Proton; the patches build with a release build of larp-linux `ca8e628`.
