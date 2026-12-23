# Bomber

A long tube with high swept wings, four engine pods and bomb doors in the belly.

![Bomber in Bevy](art/bomber-bevy.png)

[Editable Blender source](art/bomber.blend) · [Game version](assets/models/bomber.glb) · [Frames of every clip](art/bomber-clips.png)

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
| `Fire` | 2.00 | no | shots leave at 0.55, 0.75, 0.95 s |

## Nodes

```text
Bomber                      root, on the ground
    Stance                  kept between clips
        Flight              moved by clips
            Aileron L       moved by clips
            Aileron R       moved by clips
            Bay L           moved by clips
            Bay R           moved by clips
            Bomb 1          moved by clips
            Bomb 2          moved by clips
            Bomb 3          moved by clips
            Elevator L      moved by clips
            Elevator R      moved by clips
            Exhaust         marker
            Exhaust 2       marker
            Gear            kept between clips
            Muzzle          marker
    Bomber mesh             drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh bomber`. `asset-src/scripts/build.sh bomber` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
