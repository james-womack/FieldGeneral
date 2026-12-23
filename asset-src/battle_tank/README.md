# Battle tank

Heavier than the tank, in green, with an arrow-shaped turret, armored skirts, a huge slotted muzzle brake and a second gun on the roof.

![Battle tank in Bevy](art/battle_tank-bevy.png)

[Editable Blender source](art/battle_tank.blend) · [Game version](assets/models/battle_tank.glb) · [Frames of every clip](art/battle_tank-clips.png)

Drawn at scale 0.152 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 1.00 | yes | 1.885 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 1.75 | no | shots leave at 0.12 s |
| `Fire2` | 1.50 | no | shots leave at 0.2, 0.32, 0.44, 0.7, 0.82, 0.94 s |

## Nodes

```text
Battle tank                 root, on the ground
    Base                    moved by clips
        Hull                moved by clips
            Exhaust         marker
            Exhaust 2       marker
            Turret          turned by the game
                Gun         turned by the game
                    Kick    moved by clips
                        Recoilmoved by clips
                            Muzzlemarker
                Turret2     turned by the game
                    Gun2    turned by the game
                        Recoil2moved by clips
                            Muzzle2marker
        Idler               moved by clips
        Sprocket            moved by clips
    Battle tank mesh        drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh battle_tank`. `asset-src/scripts/build.sh battle_tank` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
