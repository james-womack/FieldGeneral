# HQ

A concrete command bunker with a watch tower, a dish and the tallest flag on the board.

![HQ in Bevy](art/hq-bevy.png)

[Editable Blender source](art/hq.blend) · [Game version](assets/models/hq.glb) · [Frames of every clip](art/hq-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 4.00 | yes |  |
| `Neutral` | 1.00 | yes |  |
| `Suspended` | 2.00 | yes |  |
| `Deploy` | 1.25 | no |  |
| `Captured` | 1.25 | no |  |
| `Hit` | 0.50 | no |  |

## Nodes

```text
Hq                          root, on the ground
    Body                    moved by clips
        Dish                moved by clips
        Door                moved by clips
        Flag                moved by clips
    Stand                   marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh hq`. `asset-src/scripts/build.sh hq` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
