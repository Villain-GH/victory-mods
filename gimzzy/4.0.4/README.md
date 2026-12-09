# gimzzy 4.0.4

The three patches for the GIMZZY build **4.0.4** (first person with the phone-call and apartment fixes, the speedometer, Manual 6 as of 2026-12-04), made against `GimzzyLarpV4.0.4-Src.zip`. The current set, for 4.5.1 and with the driving camera and the clutch, is in [`../`](../README.md). Apply these the same way, in order, from the root of the unpacked 4.0.4 source:

    for p in 0001 0002 0003; do git apply --check /path/to/victory-mods/gimzzy/4.0.4/$p-*.patch && git apply /path/to/victory-mods/gimzzy/4.0.4/$p-*.patch; done

Switches: `LARP_FIRST_PERSON=1`, `LARP_SPEEDOMETER=mph|kmh|1`; Manual 6 is on unless `LARP_MANUAL=0`. Same as the current set, minus `LARP_FP_DRIVECAM` and `LARP_MANUAL_CLUTCH`.
