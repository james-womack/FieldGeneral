# Raptor

[Watch the nine-second Bevy demo](art/raptor.mp4) · [Compare teams](art/raptor-bevy.png) · [Open Blender source](art/raptor.blend) · [Animated GLB](assets/models/raptor.glb)

Run `cargo run --locked` here for the Bevy 0.20.1 preview. The camera follows the jet. Hold W or S to move forward or backward and A or D to turn. Press R for a roll or L for a loop. Fire during either maneuver.

| Keys | Action |
| --- | --- |
| Space | Alternate between available missiles |
| Q / E | Launch left / right missile |
| 1–4 | Blue, red, green or purple |
| P | Play the nine-second demo |
| Esc | Reset position and animation, keeping team color |
| F12 | Save the window to `art/controls.png` when running here |

Each missile reloads after about two seconds. The demo takes over the controls until it finishes or you press Esc.

## Integrate

Load scene 0 from `models/raptor.glb`. Put position, facing and altitude on a separate gameplay parent. Blender uses +X forward and +Z up. In Bevy the nose points +X, up is +Y and the right wing extends toward +Z. The gear-up model measures about 6.24 by 6 units. Allow a radius of 3.6 for turns and more than 3 units of altitude for rolls at full scale.

The rigid hierarchy runs from Raptor to Flight, with Airframe, MissileL and MissileR beneath Flight. Each missile carries its own plume. Replace the material handle for each descendant marked `GltfMaterialName("Team")` per instance. The wings, fins and intake trim share this paint. Leave the grey chassis and ivory stars unchanged.

| Index | Clip | Seconds | Local motion |
| --- | --- | --- | --- |
| 0 | Roll | 2 | One turn around X in place |
| 1 | Loop | 4 | Vertical circle of radius 4, rising 8, rotating around Bevy +Z |
| 2 | FireR | 1.92 | Right release, ignition, flight and reload |
| 3 | FireL | 1.92 | Mirrored left launch |
| 4 | Demo | 9 | Roll, loop and right launch |

All clips have zero net travel. Play Demo alone. Roll and Loop both own Flight rotation. Fire clips can run alongside a maneuver and animate local missile transforms. The missile drops 0.65 units and accelerates forward about 25 units, then shrinks out of sight before resetting. For interruption, sample the first frame of the active clip before stopping it. The launch is visual. Use the missile transform at release for a game-owned projectile and handle hits in gameplay code.

## Controls and launch effects

Each side has an all-moving horizontal tail (`ElevatorL` or `ElevatorR`), a trailing-edge aileron and a rudder hinged along the canted fin. In Bevy, positive local Z rotation raises the trailing edge of an elevator or aileron. The rudders rotate about the tilted fin axes (0, 1, ∓0.39) for left and right respectively.

- **Roll** uses differential ailerons and tailplanes, with a short opposite input to stop the roll. The rudders follow the steering input.
- **Loop** raises both tailplanes, with smaller symmetric aileron movements and opposed rudder deflections.
- **FireR and FireL** apply a brief asymmetric correction. Each control has nested `TrimR` and `TrimL` pivots for these clips. Preserve the hierarchy when combining a shot with a maneuver.

The motor flares five frames after release. Fourteen sparks scatter behind the nozzle and 26 overlapping smoke cards drift and dissipate. The [launch still](art/launch.png) shows the [Abrams smoke texture](art/soft-ash.png), which is packed into both the blend and GLB. Use Material Preview or Rendered mode in Blender to see its feathered edges.

Port `prepare_effects` and `face_camera` from [the example](src/main.rs) with their system ordering. The first disables shadows for `Smoke • soft ash` and shadow casting for `Hot` and `Core`. The second rotates the smoke cards toward the orthographic camera after animation and before transform propagation. The baked trail turns with Flight. For persistent world-space trails, spawn smoke from the projectile in gameplay code.

## Edit and export

Open the blend in Blender 5.3. Use camera view and Space for a tracking preview. Frames 13–61 cover Roll, 68–164 cover Loop and 171–217 cover FireR at 24 fps. The exporter mirrors FireR to create FireL. Keep pivot names and frame ranges intact. Save changes, then run `./scripts/export.sh` from this directory. It bakes bevels, joins rigid details, excludes the studio and writes the GLB. The optional `scripts/build.py` generator overwrites the Blender source if run from this directory. Use it only to regenerate the original model.

Run `python3 scripts/check.py` to verify the five clips, their rest poses, animated control surfaces, particle scales and separate firing channels.

To refresh the preview, use an empty frames directory and run these commands here.

```sh
mkdir -p art/frames
CAPTURE=1 cargo run --locked
cp art/frames/-10.png art/raptor-bevy.png
cp art/frames/188.png art/launch.png
ffmpeg -framerate 24 -i art/frames/%03d.png -c:v libx264 -crf 15 -pix_fmt yuv420p -movflags +faststart art/raptor.mp4
```

## Game version

The roster calls this aircraft the Stealth Fighter. Its light version with bays instead of pylons is in [stealth_fighter](../stealth_fighter/README.md).
