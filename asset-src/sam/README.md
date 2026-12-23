# SAM

A six-wheeled truck that carries three big white missiles on an open, raised rail.

![SAM in Bevy](art/sam-bevy.png)

[Editable Blender source](art/sam.blend) · [Game version](assets/models/sam.glb) · [Frames of every clip](art/sam-clips.png)

Drawn at scale 0.152 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 1.00 | yes | 4.1888 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 2.00 | no | shots leave at 0.5 s |

## Nodes

```text
Sam                         root, on the ground
    Base                    moved by clips
        Hull                moved by clips
            Exhaust         marker
            Turret          turned by the game
                Gun         turned by the game
                    Kick    moved by clips
                        Missilemoved by clips
                    Muzzle  marker
        Wheels 1            moved by clips
        Wheels 2            moved by clips
        Wheels 3            moved by clips
    Sam mesh                drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh sam`. `asset-src/scripts/build.sh sam` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
