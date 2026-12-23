# Oil well

A nodding pump on a steel deck. Its piles reach down, so it also stands in shallow water.

![Oil well in Bevy](art/oil_well-bevy.png)

[Editable Blender source](art/oil_well.blend) · [Game version](assets/models/oil_well.glb) · [Frames of every clip](art/oil_well-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 2.00 | yes |  |
| `Neutral` | 1.00 | yes |  |
| `Suspended` | 2.00 | yes |  |
| `Captured` | 1.25 | no |  |
| `Hit` | 0.50 | no |  |

## Nodes

```text
Oil well                    root, on the ground
    Body                    moved by clips
        Beam                moved by clips
            Link            moved by clips
        Crank               moved by clips
        Exhaust             marker
        Flag                moved by clips
    Stand                   marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh oil_well`. `asset-src/scripts/build.sh oil_well` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
