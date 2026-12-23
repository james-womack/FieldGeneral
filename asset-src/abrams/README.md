# Abrams model and Bevy test range

This folder contains the [editable Blender model](art/abrams-teams.blend), [animated GLB](assets/models/abrams-rigged.glb), [static GLB](assets/models/abrams.glb), [Bevy example](src/main.rs) and export scripts. You can copy the entire folder elsewhere. [Watch the Blender preview](art/abrams-teams.mp4) or [see the Bevy window](art/abrams-bevy.png).

## Run the example

From the directory containing this README, use a Rust toolchain compatible with Bevy 0.20.1 and the included lockfile.

```sh
cargo run --locked
```

From the FieldGeneral root, run `cargo run --locked --manifest-path asset-src/abrams/Cargo.toml`. The camera follows the front tank. The rear tank stays red for comparison. This example plays visual effects only. It has no projectile simulation, damage or collision detection.

| Input | Action |
| --- | --- |
| W / S | Drive forward or reverse |
| A / D | Steer or pivot in place |
| Left / Right | Rotate turret |
| Up / Down | Raise or lower barrel |
| Space | Fire once |
| 1 / 2 / 3 / 4 | Blue, red, green or purple |
| P | Play the seven-second demonstration in place |
| R | Cancel replay and reset position and aim, keeping team color |

## Integrate into another game

### 1. Load the model

Copy `assets/models/abrams-rigged.glb` into your game's asset directory. The GLB embeds the mesh data, materials, smoke texture and four animation clips. The Blender file and Python scripts are only needed to revise the asset. Use `abrams.glb` for an unanimated display model.

In Bevy 0.20.1, keep your existing app, plugins, camera and asset root. Follow `setup` in [src/main.rs](src/main.rs) to load scene 0 and build the shared animation graph. Create a separate gameplay entity per tank and attach the scene beneath it. Apply position, facing and uniform scale to the gameplay entity. The model faces +X with +Y up in glTF. If your game uses a different forward direction, rotate a wrapper entity once and transform movement through it.

### 2. Bind the rigid rig

The moving pieces are parented rigid meshes. Import the node hierarchy, local origins and animation channels. Flattening the scene or merging across pivots removes the articulation. A skeletal skin is unnecessary for these rigid parts.

```text
Abrams
├── Chassis
├── Wheel L1…L9, Wheel R1…R9, Link 00…83
└── Turret                   local Y yaw
    ├── Turret armor
    └── Gun                  local Z elevation
        └── Kick             animated pitch impulse
            ├── Mantlet armor
            └── Recoil       animated negative local X travel
                ├── Barrel
                └── Muzzle   particle origin, local +X forward
```

After the scene loads, resolve names within that tank's descendants. Cache its own animation player and pivot entities. In the sample, `connect_rig` attaches an `AnimationGraphHandle` and stores these references in `Rig`. The `Player` filter selects the test tank. For multiple controllable units, bind every tank that needs animation and feed each one its own commands. Share the graph and asset handles while keeping playback state per instance.

### 3. Drive, aim and fire

| glTF index | Clip | Duration | How to use it |
| --- | --- | --- | --- |
| 0 | `Left` | 4 s | Seek by left belt distance |
| 1 | `Right` | 4 s | Seek by right belt distance |
| 2 | `Fire` | 1.75 s | Restart on each accepted shot |
| 3 | `Demo` | 7 s | Play alone for an in-place preview |

The example loads by index. Update the graph mapping if you change the export order. In another engine, bind clips by name and mix independent channels. Avoid a full-body crossfade that suppresses tracks during a shot.

**Motion.** The game controls hull travel. The clips animate moving parts in place. Convert world displacement to signed forward travel in model units by dividing by uniform scale. Use yaw change in radians, positive for a left turn. For each frame, compute the following values.

```text
left_distance  += forward_distance - yaw_delta * 1.27
right_distance += forward_distance + yaw_delta * 1.27
clip_seconds    = 4 * distance.rem_euclid(11.94933) / 11.94933
```

Each belt center is 1.27 units from the hull centerline. One circuit covers 11.94933 units. Pause each track clip and sample its own time. Positive modulo keeps reverse motion continuous. For a turn-based game, derive distance from the visible interpolated pose so the tracks stop while the unit waits. Avoid applying both example keyboard movement and game movement.

**Aim.** Set absolute local rotation on `Turret` and `Gun`. The initial elevation is 4 degrees. The sample clamps it to −0.055 through 0.47 radians. Leave `Kick` and `Recoil` to the firing clip. Read the world transform of `Muzzle` after pose updates for any game-owned projectile or light.

**Fire.** Start `Fire` alongside both belt clips. The example explicitly shows the first flash sample for one update to prevent a slow frame from skipping it. Sparks and smoke follow the muzzle. Port `prepare_effects` and `face_camera` to turn off particle shadows and orient the smoke cards after animation, before transform propagation. The Blender flash light is separate from these baked particles. Add a short engine light at the muzzle if desired. Keep gameplay hit timing in your simulation.

**Replay.** Stop manual playback before starting `Demo`, which also owns the turret, gun, belts and effects. On interruption, clear the kick and restore the first firing pose, then resume distance sampling. See `control` for the reset path.

### 4. Switch team colors

Create one paint handle per color and swap handles only on primitives whose `GltfMaterialName` equals `Team`. The three marked primitives cover the chassis, turret and barrel. See `paint_tanks` and `change_team`. Editing the imported material globally recolors every tank. For large armies, cache the paint entities after loading and update only on team changes. Profile the many moving links and particles at your intended unit count.

### 5. Verify the port

Run `cargo test --locked` for the sample's reversing, pivoting and team isolation checks. In the game, verify that a stationary turn moves the two belts in opposite directions, reverse rolls smoothly through the seam, and firing while aiming preserves the chosen elevation. Check that resetting mid-shot clears particles and that a second tank retains its paint. Inspect deck shadows during a full turret turn.

## Game version

[abrams-game.glb](assets/models/abrams-game.glb) is the light version for matches, within the [limits](../../docs/architecture/client.md#asset-pipeline) of 6,000 triangles and 8 drawn parts. [See it in Bevy](art/abrams-game.png). Build it with `scripts/rebuild_game.sh`, which also runs `scripts/check_game.py` and copies the result to the game's `assets/`.

It keeps the root, facing, pivots, `Team` material and `Fire` clip. It differs in these ways.

- `Track L` and `Track R` are materials with one texture row per link. Instead of playing `Left` and `Right`, **subtract** the distance driven from the texture's vertical position. One repeat is one link, 11.94933 / 42 units, which is why `track_length` in the [manifest](../README.md#units-and-buildings) is negative.
- Wheels do not turn. The mantlet recoils with the barrel.
- It has the clips `Idle` (engine shake and a small turret movement), `Move` (hull sway), `Hit` and `Destroyed`, added by [add_clips.py](scripts/add_clips.py). The empty nodes `Exhaust` and `Exhaust 2` mark where smoke leaves.
- No `Demo` clip, flash, sparks or smoke. The game creates effects at `Muzzle`.
- Paint is vertex color on one material, so a new unit needs no new material.

## Edit and rebuild

Open [art/abrams-teams.blend](art/abrams-teams.blend) in Blender 5.3. Choose a View Layer to preview Blue, Red, Green or Purple. Press Space to play. The shot begins on frame 103. Use Cycles to see the translucent smoke and cast shadows.

To regenerate the animated GLB on Linux, run [scripts/rebuild.sh](scripts/rebuild.sh) from this folder. It starts Blender 5.3 with factory settings and uses the system Python 3 to avoid conflicts with virtual environments. Back up manual edits to the GLB first.

```sh
./scripts/rebuild.sh
```

On other platforms, run the two steps directly with the local Blender and Python executables.

```sh
blender --factory-startup -noaudio -b art/abrams-teams.blend --python-exit-code 1 -P scripts/bake_abrams.py
python3 scripts/pack_abrams.py
```

The first script evaluates the Blue layer, joins rigid parts within their pivots and samples constraint motion into the intermediate `assets/models/abrams-bake.glb`. The second converts those samples into glTF channels and embeds a feathered smoke texture. A plain Blender GLB export omits these custom steps. Keep the node names, timing and track dimensions in sync with both scripts and the runtime. The static GLB is a separate reference export.
