# Refinery

Silver columns, two fat storage tanks and a flare stack, joined by pipes.

![Refinery in Bevy](art/refinery-bevy.png)

[Editable Blender source](art/refinery.blend) · [Game version](assets/models/refinery.glb) · [Frames of every clip](art/refinery-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 2.00 | yes |  |
| `Neutral` | 1.00 | yes |  |
| `Suspended` | 2.00 | yes |  |
| `Construct` | 1.00 | no |  |
| `Captured` | 1.25 | no |  |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |

## Nodes

```text
Refinery                    root, on the ground
    Body                    moved by clips
        Exhaust             marker
        Flag                moved by clips
        Valve               moved by clips
    Stand                   marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh refinery`. `asset-src/scripts/build.sh refinery` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
