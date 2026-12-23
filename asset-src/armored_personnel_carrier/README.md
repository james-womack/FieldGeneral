# Armored personnel carrier

A tall tracked box with a sloped nose, a small gun and a rear ramp.

![Armored personnel carrier in Bevy](art/armored_personnel_carrier-bevy.png)

[Editable Blender source](art/armored_personnel_carrier.blend) · [Game version](assets/models/armored_personnel_carrier.glb) · [Frames of every clip](art/armored_personnel_carrier-clips.png)

Drawn at scale 0.16 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 1.00 | yes | 1.3404 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 1.50 | no | shots leave at 0.2, 0.32, 0.44, 0.7, 0.82, 0.94 s |
| `Load` | 1.25 | no |  |
| `Unload` | 1.25 | no |  |
| `Repair` | 1.25 | no |  |

## Nodes

```text
Armored personnel carrier   root, on the ground
    Base                    moved by clips
        Hull                moved by clips
            Exhaust         marker
            Hatch           moved by clips
            Medkit          moved by clips
            Ramp            moved by clips
            Turret          turned by the game
                Gun         turned by the game
                    Recoil  moved by clips
                        Muzzlemarker
        Idler               moved by clips
        Sprocket            moved by clips
    Armored personnel carrier meshdrawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh armored_personnel_carrier`. `asset-src/scripts/build.sh armored_personnel_carrier` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
