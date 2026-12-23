# Rocket man

A launcher tube on the shoulder and a rack of spare rockets on the back.

![Rocket man in Bevy](art/rocket_man-bevy.png)

[Editable Blender source](art/rocket_man.blend) · [Game version](assets/models/rocket_man.glb) · [Frames of every clip](art/rocket_man-clips.png)

Drawn at scale 0.2 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 7.00 | yes |  |
| `Idle2` | 8.00 | yes |  |
| `Move` | 0.67 | yes | 2.971 model units per cycle |
| `Fire` | 2.00 | no | shots leave at 0.5 s |
| `Hit` | 0.50 | no |  |
| `Capture` | 1.25 | no |  |
| `Destroyed` | 1.00 | no |  |

## Nodes

```text
Rocket Man                  root, on the ground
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
    Rocket                  moved by clips
    Weapon                  moved by clips
        Muzzle              marker
    Rocket Man mesh         drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh rocket_man`. `asset-src/scripts/build.sh rocket_man` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
