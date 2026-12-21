# Abrams test range

Run the Bevy 0.20.1 example from the repository root.

```sh
cargo run --locked --manifest-path examples/abrams/Cargo.toml
```

The camera follows the front tank. The rear tank stays red so you can compare team colors. This is an animation sandbox with no collisions, projectiles or damage.

| Key | Action |
| --- | --- |
| W / S | Drive forward or reverse |
| A / D | Steer or pivot in place |
| Left / Right | Turn the turret |
| Up / Down | Raise or lower the barrel |
| Space | Fire once, including recoil, flash, sparks and smoke |
| 1 / 2 / 3 / 4 | Blue, red, green or purple |
| P | Replay the seven-second Blender sequence in place |
| R | Stop the replay and reset position and aim, keeping the team color |

## Rig and paint

Both tanks load [abrams-rigged.glb](../../assets/models/abrams-rigged.glb). The GLB uses rigid transform nodes. The example rotates `Turret` around local Y and `Gun` around local Z. The separate `Kick` and `Recoil` nodes let the gun fire while aiming.

The four clips are ordered `Left`, `Right`, `Fire`, `Demo`. The drive clips each cover a full track circuit in four seconds. Bevy samples them by distance traveled on each side. The demo clip includes the original acceleration, braking and aim. Smoke uses camera-facing cards with a soft alpha texture. The particles follow the muzzle during movement.

Each scene root has its own `Team`. Only descendants marked with `GltfMaterialName("Team")` swap paint handles. The original [static GLB](../../assets/models/abrams.glb) remains available for simpler scenes.

## Blender and asset rebuild

In [abrams-teams.blend](../../art/abrams-teams.blend), switch the View Layer between Blue, Red, Green and Purple. Press Space to play. Frame 103 starts the shot. Cycles renders translucent smoke and shadows. The solid viewport uses cavity shading with its shadow overlay disabled.

To rebuild from the repository root, use Blender 5.3 and Python 3. The first command exports the Blue layer and sampled animation data. The second converts that intermediate file into the final GLB. Keep the clip order in sync with the Bevy setup.

```sh
scripts/blender.sh -b art/abrams-teams.blend -noaudio --python-exit-code 1 -P scripts/bake_abrams.py
python3 scripts/pack_abrams.py
```
