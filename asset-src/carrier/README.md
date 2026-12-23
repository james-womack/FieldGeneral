# Carrier

One long flat deck with a slanted runway, and the island on its right side.

![Carrier in Bevy](art/carrier-bevy.png)

[Editable Blender source](art/carrier.blend) · [Game version](assets/models/carrier.glb) · [Frames of every clip](art/carrier-clips.png)

Drawn at scale 0.132 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the waterline at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 6.00 | yes |  |
| `Move` | 2.00 | yes | 14 model units per cycle |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Fire` | 1.50 | no | shots leave at 0.2, 0.32, 0.44, 0.56, 0.68, 0.8, 0.92 s |
| `Launch` | 2.00 | no |  |
| `Recover` | 2.25 | no |  |
| `Repair` | 2.00 | no |  |

## Nodes

```text
Carrier                     root, on the ground
    Hull                    moved by clips
        Cart                moved by clips
        Exhaust             marker
        Jet                 moved by clips
        Lift                moved by clips
        Radar               moved by clips
        Turret              turned by the game
            Gun             turned by the game
                Recoil      moved by clips
                    Muzzle  marker
    Carrier mesh            drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh carrier`. `asset-src/scripts/build.sh carrier` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
