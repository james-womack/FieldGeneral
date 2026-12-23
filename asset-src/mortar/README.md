# Mortar

Carries a fat tube over the shoulder, sets it up on the ground and drops a round into it.

![Mortar in Bevy](art/mortar-bevy.png)

[Editable Blender source](art/mortar.blend) · [Game version](assets/models/mortar.glb) · [Frames of every clip](art/mortar-clips.png)

Drawn at scale 0.2 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 7.00 | yes |  |
| `Idle2` | 8.00 | yes |  |
| `Move` | 0.75 | yes | 2.514 model units per cycle |
| `Fire` | 2.50 | no | shots leave at 1.3 s |
| `Hit` | 0.50 | no |  |
| `Capture` | 1.25 | no |  |
| `Destroyed` | 1.00 | no |  |

## Nodes

```text
Mortar                      root, on the ground
    Body                    moved by clips
        Arm L               moved by clips
            Forearm L       moved by clips
        Arm R               moved by clips
            Forearm R       moved by clips
    Flag                    moved by clips
    Leg L                   moved by clips
        Shin L              moved by clips
    Leg R                   moved by clips
        Shin R              moved by clips
    Shell                   moved by clips
    Weapon                  moved by clips
        Muzzle              marker
    Mortar mesh             drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh mortar`. `asset-src/scripts/build.sh mortar` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
