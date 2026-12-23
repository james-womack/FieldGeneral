# Artillery

A six-wheeled truck with a long howitzer on its back and a spade that digs in before each shot.

![Artillery in Bevy](art/artillery-bevy.png)

[Editable Blender source](art/artillery.blend) · [Game version](assets/models/artillery.glb) · [Frames of every clip](art/artillery-clips.png)

Drawn at scale 0.152 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 1.00 | yes | 4.3563 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 2.25 | no | shots leave at 0.55 s |

## Nodes

```text
Artillery                   root, on the ground
    Base                    moved by clips
        Hull                moved by clips
            Exhaust         marker
            Spade           moved by clips
            Turret          turned by the game
                Gun         turned by the game
                    Kick    moved by clips
                        Recoilmoved by clips
                            Muzzlemarker
        Wheels 1            moved by clips
        Wheels 2            moved by clips
        Wheels 3            moved by clips
    Artillery mesh          drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh artillery`. `asset-src/scripts/build.sh artillery` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
