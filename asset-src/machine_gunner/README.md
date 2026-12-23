# Machine gunner

Bare arms, a beret, ammunition belts and a very large machine gun at the hip.

![Machine gunner in Bevy](art/machine_gunner-bevy.png)

[Editable Blender source](art/machine_gunner.blend) · [Game version](assets/models/machine_gunner.glb) · [Frames of every clip](art/machine_gunner-clips.png)

Drawn at scale 0.2 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 7.00 | yes |  |
| `Idle2` | 8.00 | yes |  |
| `Move` | 0.75 | yes | 2.514 model units per cycle |
| `Fire` | 1.71 | no | shots leave at 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1, 1.1 s |
| `Hit` | 0.50 | no |  |
| `Capture` | 1.25 | no |  |
| `Destroyed` | 1.00 | no |  |

## Nodes

```text
Machine Gunner              root, on the ground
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
    Machine Gunner mesh     drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh machine_gunner`. `asset-src/scripts/build.sh machine_gunner` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
