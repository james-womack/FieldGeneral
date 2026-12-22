# Modeling for Field General

Start with the [Abrams in Bevy](abrams/art/abrams-bevy.png) and the [seven-second animation](abrams/art/abrams-teams.mp4). Use [the Blender file](abrams/art/abrams-teams.blend) to compare proportions, materials and edge widths. The [game overview](../README.md) describes a turn-based game on a 3D grid. At gameplay zoom, a player should recognize the unit, its facing and its team in a single glance.

![The Abrams test range with two team colors](abrams/art/abrams-bevy.png)

## Start a unit

1. Create a new folder under `asset-src/<unit>/`. Keep editable source in `art/`, runtime exports in `assets/models/` and any repeatable export steps in `scripts/`. Save a new Blender file before changing the reference. If using Blender MCP, check the current scene and file path first.
2. Block out the largest three shapes. For the Abrams these are the broad hull, wedge turret and oversized barrel. For a scout car, try a short body, high cab and chunky tires. Exaggerate the one feature that identifies the unit. Leave clear gaps around it.
3. Set the root at ground level, centered under the body. Use Blender Z up and +X forward. Keep the ground contact at Z = 0. Compare with the Abrams hull, about 5.5 Blender units long and 3.6 wide. These are reference proportions. Choose the game scale against a grid tile and check overhangs when rotating.
4. Inspect the silhouette from a high three-quarter view in [mild perspective](../docs/rules/interface.md#camera), from all four diagonal directions, since players rotate in quarter turns. Shrink the preview to roughly 64–96 pixels across. Make the front and rear distinct before adding small details. Compare with the Abrams side by side under the same light.
5. Round the edges that catch light. On an Abrams-sized vehicle, try bevel widths of 0.03–0.08 units with one or two segments, weighted normals and 12–24 sides on prominent cylinders. Keep broad flat planes. Use grouped details such as paired lights, vents or a hatch handle to suggest scale.
6. Leave room for motion. Pivot each moving part around its hinge and test the full range before adding trim. Avoid overlapping coplanar surfaces, especially where the rotating assembly passes over the deck. Slightly recess panels or give them real thickness.

## Paint and materials

Use **green camouflage as the default base palette for ground vehicles**. Follow the [tracked howitzer](howitzer/art/howitzer-bevy.png) for an example. Start with olive armor, break up large shapes with forest green panels and use sage on upper edges. Keep the patches large enough to read at gameplay zoom. Choose the remaining colors to suit each part's material and function. For example, use cool dark rubber on tracks, steel on exposed pistons and bright glass on optics. Keep the camouflage distinct from the saturated green team paint.

Keep the Abrams' flat colors, roughness around 0.54 and low metallic values on painted panels. The following sRGB swatches include its original desert paint for reference.

| Purpose | Reference material | Hex |
| --- | --- | --- |
| Main armor | Olive | `#829454` |
| Lit trim | Sage | `#B5BF76` |
| Camouflage and recessed armor | Forest | `#465F3D` |
| Abrams desert armor, trim and recesses | Honey sand, Sunlit trim, Ochre | `#E5B579`, `#FDD89E`, `#B18052` |
| Deep recesses | Graphite | `#2B3345` |
| Rubber and tracks | Treads | `#464F5E` |
| Exposed hardware | Steel | `#6C7986` |
| Insignia and lamps | Ivory | `#FFF6D7` |
| Optics and signal accents | Optics, Signal | `#2CDDFF`, `#FF6524` |

Reserve one material named exactly `Team` for parts that switch allegiance. Place a broad patch on each side and a visible area on top. Echo it on a smaller forward-facing piece. Keep insignia, windows and lights on independent materials. Give each patch a thin light edge on its own material, so green stays clear of olive armor and black clear of graphite recesses. Check the design in all eight [player colors](../docs/rules/interface.md#players-and-teams) and in grayscale. The game shows each player's emblem on the unit base, so do not model emblems into the unit.

These four shades are set. Orange, yellow, pink and black still need shades, checked against the paint above. The existing examples show only these four, without the edge.

| Blue | Red | Green | Purple |
| --- | --- | --- | --- |
| `#2185F5` | `#E02A32` | `#10B36D` | `#9844EC` |

Set both the Principled BSDF base color and the solid viewport display color. In the Abrams file, choose a View Layer at the top right to preview each team. Export a single paint variant to avoid overlapping geometry. The example uses Blue as its source. Bevy swaps the handle on marked primitives for each unit independently.

## Airplanes

Start with the [Raptor in Bevy](raptor/art/raptor-bevy.png) and its [flight demo](raptor/art/raptor.mp4). Use **grey as the default airframe color**. Keep the same soft highlights, simple planes and readable team markings as the ground units.

| Part | Suggested sRGB |
| --- | --- |
| Airframe and leading edges | Cloud grey `#A4B1C2`, silver `#DAE3EF` |
| Control surfaces and nose | Steel `#7888A0`, slate `#596880` |
| Intakes and canopy seal | Ink `#202A43` |
| Canopy and reflected sky | Deep blue `#104367`, cyan `#13ACD6`, glint `#88F8FF` |
| Badges and external stores | Off-white `#FFFBE8`, signal orange `#FF5624` |

- Shape the nose, wing planform and tail first. Check the silhouette from overhead and in a bank. Give the canopy a clear highlight. Keep air intakes dark enough to read from the front.
- Put `Team` on upper wing panels and outward-facing tail surfaces. Repeat it near the nose or intakes. Keep the badge and missile markings independent.
- For gear-up aircraft, center the root under the fuselage with the lowest attached part near Z = 0. Set cruising altitude on the gameplay entity. Check wingspan, diagonal tile clearance and the lowest wingtip during rolls.
- Place a flight pivot near the center of the fuselage. Roll around local +X and pitch up around −Y in Blender. Sample complete turns often enough to preserve the rotation in glTF. Document any translation in maneuver clips so the game can account for it.
- Give each detachable store a named pivot. Check clearance from the pylon before ignition, visibility beneath the wing, and the reset pose after a shot. Preview a full maneuver from a wide enough angle to see the path.

### Flight controls and clip combinations

Open the [Raptor Blender source](raptor/art/raptor.blend) in camera view and press Space. Watch from a rear three-quarter angle to check the hinges. Cut moving surfaces free of the fixed geometry, leave a narrow gap and align each pivot with its hinge. On a canted fin, tilt the rudder axis with the fin. Check the full motion against the wings, engine housings and attached stores.

| Action | What to animate |
| --- | --- |
| Roll | Move the ailerons in opposite directions. Coordinate the rudders and tailplanes, then briefly reverse the input to stop the roll. |
| Loop | Raise both elevators or pivot both all-moving tailplanes together. Ease them back to neutral on recovery. |
| Single missile launch | Add a small, brief steering correction. Mirror the correction and release position for the opposite wing. |

Keep world position, heading and altitude on a gameplay parent. The Raptor's `Flight` pivot carries the maneuver. In the exported GLB, +X points forward, +Y points up and +Z points toward the right wing. The loop rises eight model units and returns to its starting point. Allow room for that excursion even though the clip has zero net travel.

Use separate animation channels for actions that can overlap. In the [Raptor rig](raptor/README.md#controls-and-launch-effects), `Roll` and `Loop` both rotate `Flight`, so play one at a time. Each control surface has nested `TrimR` and `TrimL` pivots for launch corrections. This lets either firing clip play during a maneuver without replacing the hinge animation. Play the combined `Demo` alone.

## Rig and animate

- Use parented rigid objects for machinery. Put the yaw pivot under the chassis, elevation under yaw and any recoil or kick under elevation. Give moving nodes stable, unique names. Join static details within a moving assembly and preserve the pivot. Use a deforming skeleton for parts that actually bend.
- Put wheels at their axle centers. Separate left and right drives so a tracked vehicle can turn in place. Move the treads backward along the ground as the vehicle moves forward. Match wheel rotation to distance. Preview the loop seam in both directions.
- Keep player input and animation on separate transforms. Aiming should survive recoil. Start and end one-shot effects in a clean rest pose. The reference runs at 24 fps with a short bright flash, fast tapered sparks and slower, soft smoke. Check silhouettes at normal playback speed.
- Separate the model from the studio, camera, comparison units and ground. Bake Blender constraints into glTF transform animation. Record clip names, travel per cycle, local axes and any material conventions in the unit README. The [Abrams integration notes](abrams/README.md) describe a working example. Its scripts depend on Abrams-specific names, dimensions and frame ranges.

## Firing and rocket effects

Use the [Abrams firing animation](abrams/art/abrams-teams.mp4) as the reference for guns, rockets and missiles. Layer a brief bright flash, fast tapered sparks and slower translucent grey smoke. The flash should disappear first. Keep the smoke soft enough to see the unit's silhouette through it.

- **Guns.** Start a compact burst at the muzzle. Let overlapping puffs spread, rise and dissipate as the barrel recoils. Keep the sparks moving ahead of the cloud.
- **Rockets and missiles.** Follow the [Raptor launch](raptor/art/launch.png). Keep the bright exhaust on the motor. Release successive puffs behind the nozzle and increase their spacing as the projectile accelerates. Vary the size, sideways drift and lifetime so the trail breaks up gradually. For a turning projectile, leave emitted smoke in world space.
- **Blender.** Map the [Abrams feathered alpha texture](raptor/art/soft-ash.png) across a two-sided quad. Connect its alpha to the Principled shader's Alpha input. Use the `Smoke • soft ash` material with linear RGB (0.49, 0.57, 0.65), roughness 0.5 and alpha blending. Pack the image into the blend. Face each card toward the camera and check transparency in Material Preview or Rendered mode. Solid shading shows the underlying rectangles.
- **Bevy.** Embed the texture and UVs in the GLB and preserve `alphaMode: BLEND`. Follow `prepare_effects` and `face_camera` in the [Abrams example](abrams/src/main.rs) or [Raptor example](raptor/src/main.rs). Update card orientation after animation and before transform propagation. Disable shadow casting and receiving on smoke and shadow casting on luminous particles.
- **Playback.** Check the flash at normal speed, orbit the camera to catch edge-on cards, and interrupt and replay the shot. Reset all particles between shots. A baked local trail follows its parent during a turn, so use a world-space emitter when gameplay needs a persistent trail.

For a reload, hide the spent missile before moving it back to the pylon. Restore its scale once it is attached. On interruption, sample the rest pose so the next shot starts with a loaded rack, neutral controls and no lingering effects. Keep hit detection, damage and ammunition in gameplay code.

## Export and preview in Bevy

Save the editable blend before baking. Keep the export script separate from any generator that recreates the source. For example, [Raptor's export script](raptor/scripts/export.sh) reads the saved blend, while `raptor/scripts/build.py` overwrites it. Document both paths in the unit README, along with the Blender and Bevy versions, clip order, timing and any required runtime systems.

For an animated unit, include a small interactive Bevy example with a follow camera, visible key hints, team switching, replay and reset. Let players trigger each action independently. Keep the camera wide enough to see moving parts, the full maneuver and the start of a projectile's path.

To try the Raptor from the Field General root, run these commands.

```sh
python3 asset-src/raptor/scripts/check.py
cargo run --locked --manifest-path asset-src/raptor/Cargo.toml
```

The [GLB checks](raptor/scripts/check.py) verify clip order, rest poses, control movement, separate firing channels and embedded smoke materials. Adapt the checks to each rig. In the [interactive example](raptor/src/main.rs), try this sequence.

1. Use W/S to move and A/D to turn. Switch teams with 1–4 and check that only the marked panels change.
2. Press R to roll or L to loop. Fire with Q for the left wing or E for the right. Space alternates between available missiles.
3. Press Esc during a shot, then fire again. Check both racks and the return to neutral. Press P for the full demo.
4. Press F12 to save a screenshot when running from the unit folder. See the [capture instructions](raptor/README.md#edit-and-export) for a clean video without the controls.

## Before handing off

Inspect the exported asset in the engine at gameplay zoom. Check two differently colored instances, highlights and shadows during rotation, ground contact, motion loops, aim while moving and interruption of one-shot clips. Blender solid shading, Cycles and the game use different shadow calculations. Check for overlapping faces first, then inspect the engine lighting and shadow settings. Save a representative screenshot and a short clip alongside the source.
