# Barracks

Two long huts with pitched roofs around a drill yard. The advanced tier adds an upper floor with a tall radio mast.

![Barracks in Bevy](art/barracks-bevy.png)

[Editable Blender source](art/barracks.blend) · [Game version](assets/models/barracks.glb) · [Frames of every clip](art/barracks-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 2.00 | yes |  |
| `Produce` | 2.00 | yes |  |
| `Neutral` | 1.00 | yes |  |
| `Suspended` | 2.00 | yes |  |
| `Deploy` | 1.25 | no |  |
| `Upgrade` | 1.00 | no |  |
| `Construct` | 1.00 | no |  |
| `Captured` | 1.25 | no |  |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |

## Nodes

```text
Barracks                    root, on the ground
    Body                    moved by clips
        Advanced            moved by clips
        Door                moved by clips
        Flag                moved by clips
    Stand                   marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh barracks`. `asset-src/scripts/build.sh barracks` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
