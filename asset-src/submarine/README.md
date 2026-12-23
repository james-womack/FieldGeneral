# Submarine

A round, dark hull with a tall sail in the middle. It fires torpedoes from the bow.

![Submarine in Bevy](art/submarine-bevy.png)

[Editable Blender source](art/submarine.blend) · [Game version](assets/models/submarine.glb) · [Frames of every clip](art/submarine-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the waterline at zero.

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
| `Scan` | 1.75 | no |  |

## Nodes

```text
Submarine                   root, on the ground
    Depth                   kept between clips
        Hull                moved by clips
            Exhaust         marker
            Muzzle          marker
            Scope           moved by clips
            Screw           moved by clips
            Torpedo         moved by clips
            Tube doors      moved by clips
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh submarine`. `asset-src/scripts/build.sh submarine` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
