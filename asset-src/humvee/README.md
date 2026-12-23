# Humvee

A wide, low 4×4 with a machine gun on the roof and a first aid case for soldiers.

![Humvee in Bevy](art/humvee-bevy.png)

[Editable Blender source](art/humvee.blend) · [Game version](assets/models/humvee.glb) · [Frames of every clip](art/humvee-clips.png)

Drawn at scale 0.16 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 1.00 | yes | 5.1941 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 1.50 | no | shots leave at 0.2, 0.32, 0.44, 0.7, 0.82, 0.94 s |
| `Load` | 1.00 | no |  |
| `Unload` | 1.00 | no |  |
| `Repair` | 1.25 | no |  |

## Nodes

```text
Humvee                      root, on the ground
    Base                    moved by clips
        Front wheels        moved by clips
        Hull                moved by clips
            Door L          moved by clips
            Door R          moved by clips
            Exhaust         marker
            Medkit          moved by clips
            Turret          turned by the game
                Gun         turned by the game
                    Recoil  moved by clips
                        Muzzlemarker
        Rear wheels         moved by clips
    Humvee mesh             drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh humvee`. `asset-src/scripts/build.sh humvee` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
