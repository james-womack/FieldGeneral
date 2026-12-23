# Tracked howitzer

[Watch the seven-second demo](art/howitzer.mp4) · [Open the Blender source](art/howitzer.blend) · [Use the animated GLB](assets/models/howitzer.glb)

![Two howitzers in Bevy](art/howitzer-bevy.png)

This unit shares the Abrams running gear and effects. The rear turret has an elevated gun, twin buffers, a slotted muzzle brake and double chevron markings. Olive, forest and sage panels stay fixed. Only primitives named `Team` change paint. The Blue, Red, Green and Purple view layers preview those colors in Blender 5.3.1.

## Drive it in Bevy 0.20.1

Run `cargo run --locked --manifest-path asset-src/howitzer/Cargo.toml` from the repository root. W/S drive, A/D steer or pivot in place, left/right traverse the turret and up/down elevate the gun from 0° to 65°. Space fires, 1–4 change team, P replays and R resets pose and effects. The rear unit stays red.

## Playback

Load scene 0 with +X forward and +Y up. The root sits at ground level. Allow room for the muzzle to sweep about 6.8 model units from the turret pivot at zero elevation. The hull is about 5.5 by 3.6 units.

| Index | Clip | Seconds | Motion |
| --- | --- | --- | --- |
| 0, 1 | Left, Right | 4 each | Independent track loops, 11.94933 units per cycle |
| 2 | Fire | 1.75 | Kick, slide, flash, sparks and smoke |
| 3 | Demo | 7 | Advance, turn, aim, fire and reverse to the start |
| 4 | Move | 4 | Advance 11.94933 along local +X with both tracks |
| 5 | Turn | 4 | Pivot 90° left in place with counter-rotating tracks |
| 6 | Pivot | 4 | Traverse ±48° and raise the barrel from 24° to 62° and back |

Use Move and Turn for standalone playback. Both animate the Howitzer root. For interactive driving, move a gameplay parent and sample Left and Right instead. Subtract 1.27 times the leftward yaw change in radians from forward travel on the left, and add it on the right. Wrap each accumulated distance modulo 11.94933 and multiply by 4 / 11.94933 for clip time.

Use Pivot or rotate Turret about local Y and Gun about local Z. Fire operates beneath Gun so aim survives recoil. Play Demo alone. Reset the root and sample Fire at time zero when interrupting. See [the example](src/main.rs) for per-instance paint, camera-facing smoke and shadow settings. Muzzle is the projectile origin. The effects follow the barrel and include no projectile or damage simulation.

## Edit and verify

Open the blend and press Space. Use rendered shading to check smoke. Keep the original pivot names, Blue layer and frame timing. Run the following from this folder to export the saved blend and test playback logic.

```sh
./scripts/rebuild.sh
python3 scripts/check.py
cargo test --locked
```

The export first bakes an intermediate GLB and then packs the seven clips. The packer defines the standalone Move, Turn and Pivot motions. To **overwrite the editable blend** with a fresh build from the sibling Abrams source and Raptor smoke texture, run the following before export.

```sh
blender --factory-startup -noaudio -b ../abrams/art/abrams-teams.blend --python-exit-code 1 -P scripts/build.py
```

To record the preview from this folder, run the following with an empty frames directory.

```sh
mkdir -p frames
CAPTURE=1 cargo run --locked
cp frames/149.png art/howitzer-bevy.png
ffmpeg -framerate 24 -i frames/%03d.png -frames:v 168 -c:v libx264 -crf 16 -pix_fmt yuv420p -movflags +faststart art/howitzer.mp4
```

## Game version

[howitzer-game.glb](assets/models/howitzer-game.glb) is the light version for matches, with 5,764 triangles in 4 drawn parts. [See it in Bevy](art/howitzer-game-bevy.png) or look at the [frames of every clip](art/howitzer-game-clips.png). [build_game.py](scripts/build_game.py) takes the armor from the detailed blend and adds shared running gear with a moving track texture. It has the clips `Idle`, `Move`, `Hit`, `Destroyed` and `Fire`. The gun rests at 24°, and the manifest counts elevation from there. Rebuild it with `asset-src/scripts/all.sh howitzer`. The commands above concern the detailed model only.
