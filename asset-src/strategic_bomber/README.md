# Strategic bomber

A dark flying wing with a saw-tooth back edge, no tail and two bomb bays.

![Strategic bomber in Bevy](art/strategic_bomber-bevy.png)

[Editable Blender source](art/strategic_bomber.blend) · [Game version](assets/models/strategic_bomber.glb) · [Frames of every clip](art/strategic_bomber-clips.png)

Drawn at scale 0.148 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 2.00 | yes |  |
| `Move` | 1.00 | yes | 12 model units per cycle |
| `BankL` | 1.00 | no |  |
| `BankR` | 1.00 | no |  |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Parked` | 2.00 | yes |  |
| `TakeOff` | 1.50 | no | then loop `Idle` |
| `Land` | 1.50 | no | then loop `Parked` |
| `Fire` | 2.25 | no | shots leave at 0.6, 0.95 s |

## Nodes

```text
Strategic bomber            root, on the ground
    Stance                  kept between clips
        Flight              moved by clips
            Aileron L       moved by clips
            Aileron R       moved by clips
            Bay L           moved by clips
            Bay R           moved by clips
            Bomb 1          moved by clips
            Bomb 2          moved by clips
            Exhaust         marker
            Exhaust 2       marker
            Flap L          moved by clips
            Flap R          moved by clips
            Gear            kept between clips
            Muzzle          marker
    Strategic bomber mesh   drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh strategic_bomber`. `asset-src/scripts/build.sh strategic_bomber` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
