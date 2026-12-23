# Long-range L2L Rockets

A long eight-wheeled truck under a bundle of huge round tubes, on jacks when it fires.

![Long-range L2L Rockets in Bevy](art/long_range_l2l_rockets-bevy.png)

[Editable Blender source](art/long_range_l2l_rockets.blend) · [Game version](assets/models/long_range_l2l_rockets.glb) · [Frames of every clip](art/long_range_l2l_rockets-clips.png)

Drawn at scale 0.14 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 1.00 | yes | 4.1888 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 2.50 | no | shots leave at 0.6, 0.95, 1.3 s |

## Nodes

```text
Long range l2l rockets      root, on the ground
    Base                    moved by clips
        Hull                moved by clips
            Exhaust         marker
            Jacks           moved by clips
            Turret          turned by the game
                Gun         turned by the game
                    Kick    moved by clips
                    Muzzle  marker
                    Muzzle Rmarker
        Wheels 1            moved by clips
        Wheels 2            moved by clips
        Wheels 3            moved by clips
        Wheels 4            moved by clips
    Long range l2l rockets meshdrawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh long_range_l2l_rockets`. `asset-src/scripts/build.sh long_range_l2l_rockets` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
