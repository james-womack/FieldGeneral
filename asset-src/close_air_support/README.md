# Close air support

A stubby jet with straight wings, two fat engines on its back, twin tails and a big nose cannon.

![Close air support in Bevy](art/close_air_support-bevy.png)

[Editable Blender source](art/close_air_support.blend) · [Game version](assets/models/close_air_support.glb) · [Frames of every clip](art/close_air_support-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 2.00 | yes |  |
| `Move` | 1.00 | yes | 11 model units per cycle |
| `BankL` | 1.00 | no |  |
| `BankR` | 1.00 | no |  |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Parked` | 2.00 | yes |  |
| `TakeOff` | 1.50 | no | then loop `Idle` |
| `Land` | 1.50 | no | then loop `Parked` |
| `Fire` | 1.75 | no | shots leave at 0.35, 0.45, 0.55, 0.65, 0.75, 0.85, 0.95, 1.05, 1.15 s |

## Nodes

```text
Close air support           root, on the ground
    Stance                  kept between clips
        Flight              moved by clips
            Aileron L       moved by clips
            Aileron R       moved by clips
            Barrel          moved by clips
            Elevator L      moved by clips
            Elevator R      moved by clips
            Exhaust         marker
            Exhaust 2       marker
            Gear            kept between clips
            Muzzle          marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh close_air_support`. `asset-src/scripts/build.sh close_air_support` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
