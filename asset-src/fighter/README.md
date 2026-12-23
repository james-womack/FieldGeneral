# Fighter

A light jet with one tall tail, a big belly intake and missiles on its wing tips.

![Fighter in Bevy](art/fighter-bevy.png)

[Editable Blender source](art/fighter.blend) · [Game version](assets/models/fighter.glb) · [Frames of every clip](art/fighter-clips.png)

Drawn at scale 0.152 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 2.00 | yes |  |
| `Move` | 1.00 | yes | 16 model units per cycle |
| `BankL` | 1.00 | no |  |
| `BankR` | 1.00 | no |  |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Parked` | 2.00 | yes |  |
| `TakeOff` | 1.50 | no | then loop `Idle` |
| `Land` | 1.50 | no | then loop `Parked` |
| `Fire` | 1.50 | no | shots leave at 0.4 s |

## Nodes

```text
Fighter                     root, on the ground
    Stance                  kept between clips
        Flight              moved by clips
            Aileron L       moved by clips
            Aileron R       moved by clips
            Elevator L      moved by clips
            Elevator R      moved by clips
            Exhaust         marker
            Gear            kept between clips
            Missile         moved by clips
            Muzzle          marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh fighter`. `asset-src/scripts/build.sh fighter` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
