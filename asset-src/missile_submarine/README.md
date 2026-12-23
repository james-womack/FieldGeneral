# Missile submarine

Longer than the submarine, with its sail far forward and a humped back full of launch hatches.

![Missile submarine in Bevy](art/missile_submarine-bevy.png)

[Editable Blender source](art/missile_submarine.blend) · [Game version](assets/models/missile_submarine.glb) · [Frames of every clip](art/missile_submarine-clips.png)

Drawn at scale 0.138 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the waterline at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 2.00 | yes | 14 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Dive` | 1.50 | no | then loop `Submerged` |
| `Surface` | 1.50 | no | then loop `Idle` |
| `Submerged` | 6.00 | yes |  |
| `MoveSubmerged` | 2.00 | yes | 12 model units per cycle |
| `Fire` | 1.75 | no | shots leave at 0.35 s |
| `Fire2` | 2.25 | no | shots leave at 0.6 s |
| `Scan` | 1.75 | no |  |

## Nodes

```text
Missile submarine           root, on the ground
    Depth                   kept between clips
        Hull                moved by clips
            Exhaust         marker
            Hatches L       moved by clips
            Hatches R       moved by clips
            Missile         moved by clips
            Muzzle          marker
            Muzzle2         marker
            Screw           moved by clips
            Torpedo         moved by clips
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh missile_submarine`. `asset-src/scripts/build.sh missile_submarine` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
