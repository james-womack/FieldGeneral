# Airfield

A round hangar and a wind sock beside an open apron with runway marks. The advanced tier adds a tall control tower with a turning radar.

![Airfield in Bevy](art/airfield-bevy.png)

[Editable Blender source](art/airfield.blend) · [Game version](assets/models/airfield.glb) · [Frames of every clip](art/airfield-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 4.00 | yes |  |
| `Produce` | 2.00 | yes |  |
| `Neutral` | 1.00 | yes |  |
| `Suspended` | 2.00 | yes |  |
| `Deploy` | 1.25 | no |  |
| `Upgrade` | 1.00 | no |  |
| `Construct` | 1.00 | no |  |
| `Captured` | 1.25 | no |  |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |

## Nodes

```text
Airfield                    root, on the ground
    Body                    moved by clips
        Advanced            moved by clips
            Radar           moved by clips
        Door                moved by clips
        Flag                moved by clips
    Stand                   marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh airfield`. `asset-src/scripts/build.sh airfield` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
