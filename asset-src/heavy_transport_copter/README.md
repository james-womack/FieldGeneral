# Heavy transport copter

A long box with a rotor at each end and a ramp at the back. Carries two squads or a vehicle.

![Heavy transport copter in Bevy](art/heavy_transport_copter-bevy.png)

[Editable Blender source](art/heavy_transport_copter.blend) · [Game version](assets/models/heavy_transport_copter.glb) · [Frames of every clip](art/heavy_transport_copter-clips.png)

Drawn at scale 0.148 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 2.00 | yes |  |
| `Move` | 1.00 | yes | 9 model units per cycle |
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
Heavy transport copter      root, on the ground
    Flight                  moved by clips
        Exhaust             marker
        Exhaust 2           marker
        Ramp                moved by clips
        Rear rotor          moved by clips
        Rotor               moved by clips
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh heavy_transport_copter`. `asset-src/scripts/build.sh heavy_transport_copter` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
