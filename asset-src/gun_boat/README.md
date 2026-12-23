# Gun boat

A small, fast boat with a raked bow, one cannon in front and a wheelhouse under a radar arch.

![Gun boat in Bevy](art/gun_boat-bevy.png)

[Editable Blender source](art/gun_boat.blend) · [Game version](assets/models/gun_boat.glb) · [Frames of every clip](art/gun_boat-clips.png)

Drawn at scale 0.15 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the waterline at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 2.00 | yes | 20 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 1.50 | no | shots leave at 0.2 s |

## Nodes

```text
Gun boat                    root, on the ground
    Hull                    moved by clips
        Exhaust             marker
        Exhaust 2           marker
        Radar               moved by clips
        Turret              turned by the game
            Gun             turned by the game
                Recoil      moved by clips
                    Muzzle  marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh gun_boat`. `asset-src/scripts/build.sh gun_boat` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
