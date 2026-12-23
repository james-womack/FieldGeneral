# Models of Field General

Every unit, building and tile of the game, made in Blender 5.3.1 with shared scripts. The [model guide](MODEL_GUIDE.md) describes the look. This page describes the files, the manifests, the scripts and the viewer.

![A patch of board with units](terrain/art/terrain-bevy.png)

- `<id>/` holds one unit or building, named as in [`units.ron`](../crates/rules/data/units.ron). `art/` has the editable blend and pictures, `assets/models/` the game version, `scripts/` the generator, and `README.md` the clips and nodes.
- `tank` is the [Abrams](abrams/README.md). [Howitzer](howitzer/README.md) and [Raptor](raptor/README.md) are detailed reference models with game versions of their own, the latter as [`stealth_fighter`](stealth_fighter/README.md).
- [`terrain/`](terrain/README.md) holds all tiles, edges and loose props.
- `kit/` is the shared library, `scripts/` the commands and `viewer/` the Bevy program.

Finished files are copied to `assets/models/`, the only place the game reads.

## Work on a model

Needs Blender 5.3, Python 3 with Pillow for the pictures, the Rust toolchain of the game and gamescope for pictures without a window.

```sh
asset-src/scripts/all.sh submarine            # everything below for one or more models
asset-src/scripts/build.sh submarine          # scripts/build.py -> art/submarine.blend, overwrites changes by hand
asset-src/scripts/rebuild.sh submarine        # the saved blend -> GLB, also after changes by hand
python3 asset-src/scripts/manifest.py         # units.ron and buildings.ron
python3 asset-src/scripts/readme.py submarine # its README, from the text at the top of build.py
python3 asset-src/scripts/check.py            # limits, nodes, clips, poses and manifests of all models
asset-src/scripts/pictures.sh zoom /tmp/look submarine
```

`rebuild.sh terrain` writes `terrain.ron` as well. The tank has its own `abrams/scripts/rebuild_game.sh`. A folder with `scripts/build_game.py` keeps its reference blend and gets a second one, `art/<id>-game.blend`.

`check.py` cannot judge looks. Look at the four kinds of picture: `teams` (two teams), `clips` (eight moments of every clip), `zoom` (match size from all four diagonals in four colors, beside the Abrams) and `family` (all given models on one sheet). `board` takes seeds instead of names and lays out a patch of 12 × 12 tiles. `land` shows terrain beside units from the angle of the game's camera: `woods`, `peaks` and `hills` show every look in order, and `wood`, `range`, `mix` and `low` a small landscape, optionally with a seed and a quarter turn of the camera, as in `range-2-1`.

### The kit

| File | What it has |
| --- | --- |
| `kit.py` | Shapes, team panels, pivots, exhausts, clips, weapons and foot poses |
| `parts.py` | Soldiers, flags and the idle life of foot units |
| `wheels.py`, `wings.py`, `hulls.py` | Running gear, wings and hulls, with the clips that all vehicles, aircraft or ships share |
| `yard.py` | Ground plate, doors, roofs and the clips of buildings |
| `land.py` | Tiles, edges, trees, rocks and props |
| `borrow.py` | Takes parts from a detailed blend |
| `bake.py`, `bake_land.py`, `glb.py` | Blend to GLB with vertex colors |

`build.py` of most models uses only functions that pass the safe mode of blender-mcp. Paste the kit files and `build.py` without their `from … import` lines into `execute_blender_code` to build a model in an open Blender. Models that borrow from another blend, and the terrain, need the scripts.

## Viewer

One viewer serves all models, instead of an example program per model as the first three have.

```sh
cargo run --locked --manifest-path asset-src/viewer/Cargo.toml -- submarine
```

| Input | Action |
| --- | --- |
| W S A D | Move and turn, with the clip that fits its state |
| Arrows | Aim within the limits of the first weapon |
| Space, F | First and second weapon |
| Buttons, P | Any clip, replay the last one |
| 1–5, T | Team color or neutral, second tier of a building |
| [ ], R, F12 | Previous and next model, reset, save the window |

A second one in red stands beside the model. A small flash marks each shot, as the game makes the real effects. `-- --try <folder> <id> <clip>…` presses keys and buttons by itself and saves the window after each.

## Manifests

Distances are in model units before `scale` unless noted. +X is forward and +Y up. The game sets position, facing and altitude.

### Units and buildings

`assets/models/units.ron` is in roster order, `buildings.ron` in the order of `scripts/manifest.py`.

| Field | Meaning |
| --- | --- |
| `id`, `file` | Name in the rules, path below `assets/` |
| `scale` | Uniform scale on a 1 × 1 tile |
| `domain` | `foot`, `ground`, `air`, `sea` or `building`. A ship has its waterline at zero, aircraft their lowest part in flight |
| `clips.name`, `seconds`, `loops` | A clip and its length |
| `clips.distance` | Travel during one cycle. Advance the clip by distance moved, not by time, so that feet and wheels do not slide. Zero for the others |
| `clips.then` | Loop to play after a one-shot that changes the state, such as `Submerged` after `Dive`. Empty for `Idle` |
| `weapons.clip`, `shots` | Clip of the weapon and the seconds at which shots leave, for effects and sound. Weapons are in the order of the rules |
| `weapons.muzzles` | Nodes where shots leave, along their +X, used in turn |
| `weapons.turrets`, `guns` | Nodes to turn around Y and to raise around Z. No clip touches them. Without turrets, turn the whole unit |
| `weapons.elevation` | Lowest and highest gun angle in degrees, counted **from the angle at rest**. Multiply the rest rotation instead of replacing it: artillery and launchers rest raised |
| `track_length` | Length of one repeat of the texture on `Track L` and `Track R`. Add `distance / track_length` to its vertical offset. Zero without tracks, negative on the tank, whose texture runs the other way |
| `exhausts` | Empty nodes where smoke leaves along their +X. The models contain no smoke |
| `stand`, `stand_scale` | Buildings only: where a unit stands on the pad, and the extra scale for it there |
| `tiers` | Buildings only: whether the node `Advanced` exists. Hide it for the basic tier |

Clips fall into layers. Nodes that hold a state (`Stance` and `Gear` of aircraft, `Depth` of submarines, `Beach` of landers) are moved only by the clips that change or hold that state. `Fire`, `Hit` and the like leave them alone, so a submerged submarine can fire submerged, as long as the player does not reset nodes that a new clip does not touch. All one-shots start and end at the rest pose. The exceptions are `Destroyed`, which ends hidden, `Construct` and `Upgrade`, which start hidden, and clips with a `then`.

| Clips | Who |
| --- | --- |
| `Idle`, `Move`, `Hit`, `Destroyed` | All units |
| `Fire`, `Fire2` | First and second weapon |
| `Idle2`, `Capture` | Foot units. `Idle2` is a rarer idle that starts and ends like `Idle` |
| `Build`, `Clear`, `Demolish`, `Repair` | Engineer. `Repair` also Humvee, Armored Personnel Carrier and Carrier |
| `Load`, `Unload` | Transports |
| `Parked`, `TakeOff`, `Land`, `BankL`, `BankR` | Aircraft. Those with rotors also `HitParked`, with still blades |
| `Dive`, `Surface`, `Submerged`, `MoveSubmerged` | Submarines |
| `Scan` | Units with sonar |
| `Beach`, `Beached`, `MoveBeached`, `Refloat` | Landers |
| `Launch`, `Recover` | Carrier |
| `Idle`, `Hit`, `Captured`, `Neutral`, `Suspended`, `Construct`, `Destroyed` | Buildings. The HQ has no `Construct` or `Destroyed`, the Oil Well neither, the work site no owner clips |
| `Deploy` | HQ, Radar and producers |
| `Produce`, `Upgrade` | Producers |

### Terrain

`assets/models/terrain.ron` lists meshes by name in `assets/models/terrain/`. One unit is one tile, and one material with vertex colors serves all of them. [`board.rs`](viewer/src/board.rs) of the viewer lays out a whole map with it.

| Field | Meaning |
| --- | --- |
| `level`, `water` | Height of one elevation level, and of water relative to the land at its level, in tiles |
| `spread` | Where two terrains meet at equal height, the one listed first lays its `fringe` over the other |
| `pieces.mesh`, `file` | Name of the mesh and its GLB |
| `pieces.terrain`, `kind` | What it is for. The kinds are explained in the [terrain notes](terrain/README.md) |
| `pieces.sides` | Edges the piece joins at rest: +X, +Z, −X, −Z. Turn it in quarter turns until they fit |
| `pieces.weight` | How often to pick it among those that fit |
| `pieces.turns` | 4 when any quarter turn looks right, else 1 |
| `pieces.stand` | Only for `ground`: height of the ground in the middle of the tile, where a unit stands. 0 for flat land |
| `props.scale` | Smallest and largest scale of a loose prop |
| `scatter` | Per terrain, the fewest and most props on a tile and the weight of each. Hills and mountains have none, as their slopes would bury them |

Pick by a hash of the tile and the map, so that a map always looks the same. Place props in a ring near the edge, 0.36 to 0.45 from the middle, clear of units. The single trees `pine-1` to `pine-4`, `leaf-1` to `leaf-4`, `birch-1` and `birch-2` are not in `scatter`. They are for the land around the board.
