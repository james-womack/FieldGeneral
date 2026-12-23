# Sniper

A wide hat and a leafy cape, with a rifle longer than the soldier is tall.

![Sniper in Bevy](art/sniper-bevy.png)

[Editable Blender source](art/sniper.blend) · [Game version](assets/models/sniper.glb) · [Frames of every clip](art/sniper-clips.png)

Drawn at scale 0.2 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 7.00 | yes |  |
| `Idle2` | 8.00 | yes |  |
| `Move` | 0.67 | yes | 2.971 model units per cycle |
| `Fire` | 1.92 | no | shots leave at 0.8 s |
| `Hit` | 0.50 | no |  |
| `Capture` | 1.25 | no |  |
| `Destroyed` | 1.00 | no |  |

## Nodes

```text
Sniper                      root, on the ground
    Body                    moved by clips
        Arm L               moved by clips
            Forearm L       moved by clips
        Arm R               moved by clips
            Forearm R       moved by clips
        Head                moved by clips
    Flag                    moved by clips
    Leg L                   moved by clips
        Shin L              moved by clips
    Leg R                   moved by clips
        Shin R              moved by clips
    Weapon                  moved by clips
        Muzzle              marker
    Sniper mesh             drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh sniper`. `asset-src/scripts/build.sh sniper` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
