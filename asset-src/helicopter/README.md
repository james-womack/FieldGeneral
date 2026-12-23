# Helicopter

A slim gunship with a stepped glass cockpit, rocket pods on stub wings and a gun under the chin.

![Helicopter in Bevy](art/helicopter-bevy.png)

[Editable Blender source](art/helicopter.blend) · [Game version](assets/models/helicopter.glb) · [Frames of every clip](art/helicopter-clips.png)

Drawn at scale 0.155 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 2.00 | yes |  |
| `Move` | 1.00 | yes | 9 model units per cycle |
| `BankL` | 1.00 | no |  |
| `BankR` | 1.00 | no |  |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Parked` | 2.00 | yes |  |
| `TakeOff` | 1.50 | no | then loop `Idle` |
| `Land` | 1.50 | no | then loop `Parked` |
| `HitParked` | 0.50 | no | then loop `Parked` |
| `Fire` | 1.50 | no | shots leave at 0.3, 0.42, 0.54, 0.66 s |
| `Fire2` | 1.50 | no | shots leave at 0.25, 0.4, 0.55, 0.7, 0.85 s |

## Nodes

```text
Helicopter                  root, on the ground
    Flight                  moved by clips
        Exhaust             marker
        Exhaust 2           marker
        Muzzle              marker
        Muzzle R            marker
        Rotor               moved by clips
        Tail rotor          moved by clips
        Turret              turned by the game
            Gun             turned by the game
                Recoil      moved by clips
                    Muzzle2 marker
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh helicopter`. `asset-src/scripts/build.sh helicopter` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
