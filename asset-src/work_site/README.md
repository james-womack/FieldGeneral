# Work site

Scaffolding, a small crane and barriers around an open pit. It looks the same whatever is being built.

![Work site in Bevy](art/work_site-bevy.png)

[Editable Blender source](art/work_site.blend) · [Game version](assets/models/work_site.glb) · [Frames of every clip](art/work_site-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 4.00 | yes |  |
| `Construct` | 1.00 | no |  |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |

## Nodes

```text
Work site                   root, on the ground
    Body                    moved by clips
        Crane               moved by clips
    Stand                   marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh work_site`. `asset-src/scripts/build.sh work_site` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
