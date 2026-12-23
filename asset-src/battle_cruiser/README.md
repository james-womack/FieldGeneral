# Battle cruiser

Two towers, twin guns at both ends and big slanted missile tubes along its sides.

![Battle cruiser in Bevy](art/battle_cruiser-bevy.png)

[Editable Blender source](art/battle_cruiser.blend) · [Game version](assets/models/battle_cruiser.glb) · [Frames of every clip](art/battle_cruiser-clips.png)

Drawn at scale 0.141 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the waterline at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 2.00 | yes | 15 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 2.00 | no | shots leave at 0.3, 0.6 s |
| `Fire2` | 1.50 | no | shots leave at 0.2, 0.34 s |

## Nodes

```text
Battle cruiser              root, on the ground
    Hull                    moved by clips
        Exhaust             marker
        Missile L           moved by clips
        Missile R           moved by clips
        Muzzle              marker
        Muzzle R            marker
        Radar               moved by clips
        Turret2             turned by the game
            Gun2            turned by the game
                Recoil      moved by clips
                    Muzzle2 marker
        Turret2 B           turned by the game
            Gun2 B          turned by the game
                Recoil B    moved by clips
                    Muzzle2 Bmarker
    Battle cruiser mesh     drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh battle_cruiser`. `asset-src/scripts/build.sh battle_cruiser` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
