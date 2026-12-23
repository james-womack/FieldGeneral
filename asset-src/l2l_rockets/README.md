# L2L Rockets

A six-wheeled truck with an armored nose and a square block of twelve rocket tubes.

![L2L Rockets in Bevy](art/l2l_rockets-bevy.png)

[Editable Blender source](art/l2l_rockets.blend) · [Game version](assets/models/l2l_rockets.glb) · [Frames of every clip](art/l2l_rockets-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 1.00 | yes | 4.5239 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 2.00 | no | shots leave at 0.3, 0.46, 0.62, 0.78, 0.94, 1.1 s |

## Nodes

```text
L2l rockets                 root, on the ground
    Base                    moved by clips
        Hull                moved by clips
            Exhaust         marker
            Turret          turned by the game
                Gun         turned by the game
                    Kick    moved by clips
                    Muzzle  marker
                    Muzzle Rmarker
        Wheels 1            moved by clips
        Wheels 2            moved by clips
        Wheels 3            moved by clips
    L2l rockets mesh        drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh l2l_rockets`. `asset-src/scripts/build.sh l2l_rockets` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
