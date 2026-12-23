# Heavy lander

A hovercraft on a black skirt with two big fans at the stern and a wide deck for vehicles.

![Heavy lander in Bevy](art/heavy_lander-bevy.png)

[Editable Blender source](art/heavy_lander.blend) · [Game version](assets/models/heavy_lander.glb) · [Frames of every clip](art/heavy_lander-clips.png)

Drawn at scale 0.142 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the waterline at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 2.00 | yes | 18 model units per cycle |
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
Heavy lander                root, on the ground
    Beach                   kept between clips
        Hull                moved by clips
            Exhaust         marker
            Exhaust 2       marker
            Fan L           moved by clips
            Fan R           moved by clips
            Radar           moved by clips
            Ramp            moved by clips
            Skirt           moved by clips
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh heavy_lander`. `asset-src/scripts/build.sh heavy_lander` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
