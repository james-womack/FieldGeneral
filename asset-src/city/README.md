# City

Apartment blocks of different heights around a small square with a tree.

![City in Bevy](art/city-bevy.png)

[Editable Blender source](art/city.blend) · [Game version](assets/models/city.glb) · [Frames of every clip](art/city-clips.png)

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
City                        root, on the ground
    Body                    moved by clips
        Exhaust             marker
        Fan                 moved by clips
        Flag                moved by clips
    Stand                   marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh city`. `asset-src/scripts/build.sh city` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
