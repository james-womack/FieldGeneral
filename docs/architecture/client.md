# Client, interface and assets

[Index](../INDEX.md) · [R13](../rounds/13.md) · [Match interface](../rules/interface.md) · [Motion, accessibility and sound](../rules/presentation.md) · [Screens](../rules/screens.md) · [Model guide](../../asset-src/MODEL_GUIDE.md) · [Roster](../rules/roster.md)

All items are **Default** and numbers are **provisional**.

## Structure

**13.42** Bevy draws what the [view](information.md#views) says and sends commands. It holds no rules.

| Part | Does |
| --- | --- |
| Link | Exchanges messages with the [session](platform.md#boundaries), in the same program or online |
| Known board | The player's current view, replaced only by shown events |
| Player | Plays shown events in order at the chosen [speed](../rules/presentation.md#playback). Skip jumps to the known board |
| Board | Terrain, units, markers and effects |
| Interface | Panels, timeline, menus and editor |

- Game screens are Bevy states: menu, lobby, match, cover screen, results, replay, editor and lesson.
- Orders use the known board, not the animation, so the next order can be given while a move still [plays](../rules/presentation.md#motion).
- The cover screen for a [handoff](../rules/screens.md#waiting-and-handoff) removes the last player's view from memory before naming the next one. It does not only draw over it.
- The editor and [lessons](../rules/screens.md#lessons) reuse the board, camera and input. Test play starts a normal session.

## Rendering

**13.43** Bevy's standard 3D renderer with a mild perspective camera.

- Build terrain as 16 × 16 tile pieces, rebuilt only when the known map changes.
- Find the pointed tile by calculation from the camera and heights, not by testing models. Every tile stays selectable behind tall objects.
- Fog, reachable tiles, ranges and threats are one grid texture over the terrain, with [patterns](../rules/presentation.md#accessibility) as well as colors.
- Far out, switch units to flat icons. At most 480 units and buildings may be in sight at once in the eight-player test.
- Chance picks each tile's variant, turn, loose props and shade from its place alone, so a map looks the same every time.
- Water has a sunken bed and a see-through surface that darkens away from the shore. One [shader](../../assets/shaders/water.wesl) moves ripples and foam, and swells only where the water is wide. None of it means anything in the rules, which have [one kind of water](../rules/terrain.md#ground).
- The land goes on around the map beyond the widest view, duller than the map and behind a dark rim, so the map does not float in the dark and nobody takes that land for tiles. No tree stands near enough to hide one.
- Outlines behind high ground, team paint and markers use only the view.

## Interface and input

**13.44** Bevy's own [interface and focus tools](https://bevy.org/news/bevy-0-20/) with the game's own look. Bevy's Feathers widgets are made for editors, so do not base the game's style on them.

- One list of named game actions sits between devices and the game. Keys, mouse and gamepad buttons are assigned to actions, so [remapping](../rules/interface.md#orders) and prompts work the same everywhere.
- Every control can take focus and carries a text label. The tile cursor uses the same path as the mouse.
- Ship a font covering at least Latin letters. Bevy's built-in one has only basic English characters.
- Titles and buttons use the stencil font Black Ops One, in menus and in the match. Everything else uses Noto Sans.
- Portraits are pictures of the game's own models on the land under them, taken once per model, player color and terrain when first needed. The whole model shows. A unit without a tile, such as one still in a factory, stands on plains.
- Behind the menus the game's own [models](#asset-pipeline) act on a map that scrolls past, all drawn live. It knows nothing about the match. On one device the board is out of the camera's reach there. **Moving menu background** stops it. A match stays behind its own menu, out of focus and without panels. On one device it is blurred until nobody can study it ([M5](../rules/screens.md#menus-and-lobby)). Elsewhere **Blur the match behind the menu** turns it off.
- All text comes from the [text file](content.md#data-files). Test every screen at 80% and 200% size.

## Models in action

The client reads each model's size, clips and firing times from the lists beside the models, so a new model needs no code. Units play their idle clip out of step with each other, and running engines smoke. Only drawn units do either, so they reveal nothing.

Explosions follow the damage type: bullets throw up dirt, shells burst and explosives raise a mushroom cloud. Destroyed vehicles leave a turret, wheels and plates for 6 to 10 seconds, soldiers their helmet, rifle and pack. They start only from [shown events](../rules/presentation.md#accessibility) whose target the player saw, and the cover between two players removes what is left. Nothing in the rules reads them. Smoke, fire and dust are particles of [`bevy_hanabi`](platform.md#versions), solid pieces are meshes, and a pause stops both.

## Audio

**13.45** Bevy's built-in audio with Ogg Vorbis files. One table maps shown events to sounds, so an unshown event has no path to one.

- Separate volume groups for music, environment, effects, alerts and menus. Rules for [shared devices](../rules/presentation.md#sound) apply in this one place.
- Environmental sound reads the known board only.

## Asset pipeline

**13.46** Keep the [model guide](../../asset-src/MODEL_GUIDE.md) and its flow from Blender to GLB. Add a **game version** of each model beside the detailed one.

The current [Abrams](../../asset-src/abrams/README.md) and howitzer each have 247 nodes, 319 separately drawn parts and 28,000 to 35,000 triangles, and the Raptor 116 parts. Hundreds of such units would be far too much, mainly because every track link and smoke puff is its own part.

| Game version limit | Value |
| --- | ---: |
| Triangles | 6,000 |
| Drawn parts | 8 |
| Moving nodes | 12 |
| File size | 1 MB |

- Move track texture instead of links. Create smoke and flashes in the game from shared effects.
- Keep the root, `Team` material, pivots, clip names and facing as they are. The detailed model stays for the Unit Directory and promotion.
- A check script reads each GLB for limits, names, clips and the `Team` material. It extends the existing [Raptor check](../../asset-src/raptor/README.md).
- Source files stay in `asset-src/`, and only game files are copied to `assets/`. Missing models show a labeled block, so play never waits for art.
- **Open** Shades for orange, yellow, pink and black ([M4](../reviews/round-12-audit.md#decisions)). Use plain temporary ones, marked as such, until the art work.
