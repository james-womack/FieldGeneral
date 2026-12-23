# Stealth fighter

The game version of the Raptor. It keeps the detailed airframe and trades the wing pylons for belly bays, which open for a launch.

![Stealth fighter in Bevy](art/stealth_fighter-bevy.png)

[Editable Blender source](art/stealth_fighter.blend) · [Game version](assets/models/stealth_fighter.glb) · [Frames of every clip](art/stealth_fighter-clips.png)

Drawn at scale 0.15 on a 1 × 1 tile. +X points forward and +Y up in Bevy, with the ground at zero.

## Clips

| Clip | Seconds | Loops | Notes |
| --- | ---: | --- | --- |
| `Idle` | 2.00 | yes |  |
| `Move` | 1.00 | yes | 16 model units per cycle |
| `BankL` | 1.00 | no |  |
| `BankR` | 1.00 | no |  |
| `Hit` | 0.50 | no |  |
| `Destroyed` | 1.00 | no |  |
| `Parked` | 2.00 | yes |  |
| `TakeOff` | 1.50 | no | then loop `Idle` |
| `Land` | 1.50 | no | then loop `Parked` |
| `Fire` | 1.75 | no | shots leave at 0.6 s |

## Nodes

```text
Stealth fighter             root, on the ground
    Stance                  kept between clips
        Flight              moved by clips
            Aileron L       moved by clips
            Aileron R       moved by clips
            Bay L           moved by clips
            Bay R           moved by clips
            Elevator L      moved by clips
            Elevator R      moved by clips
            Exhaust 2.001   marker
            Exhaust.001     marker
            Gear            kept between clips
            Missile         moved by clips
            Muzzle          marker
    Stealth fighter mesh    drawn mesh
```

Rebuild the game version from the saved blend with `asset-src/scripts/rebuild.sh stealth_fighter`. `asset-src/scripts/build.sh stealth_fighter` generates the blend again and overwrites changes made by hand. Shared conventions and the viewer are in the [asset notes](../README.md).
