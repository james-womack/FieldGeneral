# Cruiser

A tall block with flat radar faces and a field of launch cells in front. One gun on the bow.

![Cruiser in Bevy](art/cruiser-bevy.png)

[Editable Blender source](art/cruiser.blend) · [Game version](assets/models/cruiser.glb) · [Frames of every clip](art/cruiser-clips.png)

Drawn at scale 0.146 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the waterline at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 2.00 | yes | 16 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 1.75 | no | shots leave at 0.35 s |
| `Fire2` | 1.50 | no | shots leave at 0.2 s |

## Nodes

```text
Cruiser                     root, on the ground
    Hull                    moved by clips
        Cell lid            moved by clips
        Exhaust             marker
        Exhaust 2           marker
        Missile             moved by clips
        Muzzle              marker
        Radar               moved by clips
        Turret2             turned by the game
            Gun2            turned by the game
                Recoil      moved by clips
                    Muzzle2 marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh cruiser`. `asset-src/scripts/build.sh cruiser` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
