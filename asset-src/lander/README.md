# Lander

An open steel box with a bow ramp and a small wheelhouse at the stern. Carries two squads.

![Lander in Bevy](art/lander-bevy.png)

[Editable Blender source](art/lander.blend) · [Game version](assets/models/lander.glb) · [Frames of every clip](art/lander-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the waterline at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 2.00 | yes | 14 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Beach` | 1.25 | no | then loop `Beached` |
| `Beached` | 4.00 | yes |  |
| `MoveBeached` | 1.00 | yes | 5 model units per cycle |
| `Refloat` | 1.25 | no | then loop `Idle` |
| `Load` | 1.50 | no |  |
| `Unload` | 1.50 | no |  |

## Nodes

```text
Lander                      root, on the ground
    Beach                   kept between clips
        Hull                moved by clips
            Exhaust         marker
            Radar           moved by clips
            Ramp            moved by clips
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh lander`. `asset-src/scripts/build.sh lander` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
