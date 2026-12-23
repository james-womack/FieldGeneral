# Battleship

A broad hull with three huge triple turrets around a stepped tower.

![Battleship in Bevy](art/battleship-bevy.png)

[Editable Blender source](art/battleship.blend) · [Game version](assets/models/battleship.glb) · [Frames of every clip](art/battleship-clips.png)

Drawn at scale 0.136 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the waterline at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 2.00 | yes | 12 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 2.25 | no | shots leave at 0.3, 0.5, 0.7 s |
| `Fire2` | 1.50 | no | shots leave at 0.2, 0.4, 0.6 s |

## Nodes

```text
Battleship                  root, on the ground
    Hull                    moved by clips
        Exhaust             marker
        Turret              turned by the game
            Gun             turned by the game
                Recoil      moved by clips
                    Muzzle  marker
        Turret B            turned by the game
            Gun B           turned by the game
                Recoil B    moved by clips
                    Muzzle Bmarker
        Turret C            turned by the game
            Gun C           turned by the game
                Recoil C    moved by clips
                    Muzzle Cmarker
        Turret2             turned by the game
            Muzzle2         marker
            Recoil2         moved by clips
    Battleship mesh         drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh battleship`. `asset-src/scripts/build.sh battleship` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
