# Factory

A brick hall with a saw-tooth roof, a chimney and a rolling gate wide enough for a tank. The advanced tier adds a second chimney and a yellow gantry crane.

![Factory in Bevy](art/factory-bevy.png)

[Editable Blender source](art/factory.blend) · [Game version](assets/models/factory.glb) · [Frames of every clip](art/factory-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 4.00 | yes |  |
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
Factory                     root, on the ground
    Body                    moved by clips
        Advanced            moved by clips
            Exhaust 2       marker
            Hook            moved by clips
        Door                moved by clips
        Exhaust             marker
        Flag                moved by clips
    Stand                   marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh factory`. `asset-src/scripts/build.sh factory` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
