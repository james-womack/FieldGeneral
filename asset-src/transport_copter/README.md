# Transport copter

A rounded cabin with big sliding side doors, one broad rotor and a slim tail. Carries one squad.

![Transport copter in Bevy](art/transport_copter-bevy.png)

[Editable Blender source](art/transport_copter.blend) · [Game version](assets/models/transport_copter.glb) · [Frames of every clip](art/transport_copter-clips.png)

Drawn at scale 0.15 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 2.00 | yes |  |
| `Move` | 1.00 | yes | 10 model units per cycle |
| `BankL` | 1.00 | no |  |
| `BankR` | 1.00 | no |  |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Parked` | 2.00 | yes |  |
| `TakeOff` | 1.50 | no | then loop `Idle` |
| `Land` | 1.50 | no | then loop `Parked` |
| `HitParked` | 0.50 | no | then loop `Parked` |
| `Load` | 1.25 | no |  |
| `Unload` | 1.25 | no |  |

## Nodes

```text
Transport copter            root, on the ground
    Flight                  moved by clips
        Door L              moved by clips
        Door R              moved by clips
        Exhaust             marker
        Exhaust 2           marker
        Rotor               moved by clips
        Tail rotor          moved by clips
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh transport_copter`. `asset-src/scripts/build.sh transport_copter` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
