# Naval yard

A boat hall and offices beside a slipway that runs down to the water. The side at +X faces the water. The advanced tier adds a tall harbor crane.

![Naval yard in Bevy](art/naval_yard-bevy.png)

[Editable Blender source](art/naval_yard.blend) · [Game version](assets/models/naval_yard.glb) · [Frames of every clip](art/naval_yard-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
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
Naval yard                  root, on the ground
    Body                    moved by clips
        Advanced            moved by clips
            Crane           moved by clips
        Door                moved by clips
        Exhaust             marker
        Flag                moved by clips
    Stand                   marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh naval_yard`. `asset-src/scripts/build.sh naval_yard` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
