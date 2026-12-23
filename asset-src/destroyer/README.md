# Destroyer

A lean ship with one gun, two funnels, torpedo tubes across the middle and a dipping sonar at the stern.

![Destroyer in Bevy](art/destroyer-bevy.png)

[Editable Blender source](art/destroyer.blend) · [Game version](assets/models/destroyer.glb) · [Frames of every clip](art/destroyer-clips.png)

Drawn at scale 0.152 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the waterline at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 2.00 | yes | 18 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 1.50 | no | shots leave at 0.2 s |
| `Fire2` | 2.00 | no | shots leave at 0.3 s |
| `Scan` | 1.75 | no |  |

## Nodes

```text
Destroyer                   root, on the ground
    Hull                    moved by clips
        Exhaust             marker
        Exhaust 2           marker
        Radar               moved by clips
        Sonar               moved by clips
        Turret              turned by the game
            Gun             turned by the game
                Recoil      moved by clips
                    Muzzle  marker
        Turret2             turned by the game
            Muzzle2         marker
            Torpedo         moved by clips
    Destroyer mesh          drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh destroyer`. `asset-src/scripts/build.sh destroyer` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
