# Anti-Air Machine Gunner

A small pickup with four long barrels on the bed and a search radar over the cab.

![Anti-Air Machine Gunner in Bevy](art/anti_air_machine_gunner-bevy.png)

[Editable Blender source](art/anti_air_machine_gunner.blend) · [Game version](assets/models/anti_air_machine_gunner.glb) · [Frames of every clip](art/anti_air_machine_gunner-clips.png)

Drawn at scale 0.165 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 1.00 | yes | 4.6077 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 1.75 | no | shots leave at 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.9, 1, 1.1, 1.2, 1.3, 1.4 s |

## Nodes

```text
Anti-air machine gunner     root, on the ground
    Base                    moved by clips
        Front wheels        moved by clips
        Hull                moved by clips
            Exhaust         marker
            Radar           moved by clips
            Turret          turned by the game
                Gun         turned by the game
                    Muzzle  marker
                    Muzzle Rmarker
                    Recoil Lmoved by clips
                    Recoil Rmoved by clips
        Rear wheels         moved by clips
    Anti-air machine gunner meshdrawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh anti_air_machine_gunner`. `asset-src/scripts/build.sh anti_air_machine_gunner` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
