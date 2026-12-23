# Radar

One huge curved antenna that turns on a squat concrete base.

![Radar in Bevy](art/radar-bevy.png)

[Editable Blender source](art/radar.blend) · [Game version](assets/models/radar.glb) · [Frames of every clip](art/radar-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 4.00 | yes |  |
| `Neutral` | 1.00 | yes |  |
| `Suspended` | 2.00 | yes |  |
| `Deploy` | 1.25 | no |  |
| `Construct` | 1.00 | no |  |
| `Captured` | 1.25 | no |  |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |

## Nodes

```text
Radar                       root, on the ground
    Body                    moved by clips
        Antenna             moved by clips
        Door                moved by clips
        Exhaust             marker
        Flag                moved by clips
    Stand                   marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh radar`. `asset-src/scripts/build.sh radar` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
