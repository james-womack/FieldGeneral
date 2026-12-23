# Implementation plan

[Index](../INDEX.md) · [R13](../rounds/13.md) · [Architecture](overview.md) · [Tests and targets](delivery.md) · [README milestones](../../README.md)

Checked in the [Round 13 audit](../reviews/round-13-audit.md). Work begins only when asked. Each stage ends playable or testable and passes everything from earlier stages. Stages match the README milestones, with 6 split into parts.

| Stage | README | Needs | Release point |
| --- | --- | --- | --- |
| 0 Setup | — | Approval of this plan | |
| 1 Turn order | 1 | 0 | |
| 2 Small 3D match | 2 | 1 | |
| 3 Basic editor | 3 | 2 | Prototype, first play tests by the owner |
| 4 Terrain, sight and fog | 4 | 1–3 | |
| 5a Economy and buildings | 5 | 4 | |
| 5b Air, sea and transport | 5 | 5a | Minimum playable version |
| 6a AI | 6 | 5b | |
| 6b Online | 6 | 5b, and AI takeover from 6a to finish | |
| 6c Full editor and random maps | 6 | 5b, and AI seats from 6a | |
| 6d Lessons, access and finish | 6 | 6a–6c | First playtest |
| 7 Playtest changes | — | 6d | |
| 8 Early access | — | 7 | Early access |
| 9 Full release | — | 8 | Full release |

6a and 6b can overlap. If one person works alone, do AI first, since it also makes testing everything else easier.

## Stage 0 — Setup

**Build** Workspace, pinned versions, automatic checks for [banned features](simulation.md#repeatable-results), Windows and Linux builds, first [data files](content.md#data-files), exact number types.

**Accept**, results on 2026-12-22

| Test | Result |
| --- | --- |
| Both systems build and test from a fresh copy with [one command](platform.md#one-command) | Linux passes. **Windows not run yet.** A Windows compile check from Linux passes, but nothing was linked or run. **Decided** Postponed to the end of [stage 3](#stage-3--basic-editor), once the basic editor works |
| Using a hash map, floating point or clock in `sim` fails the build | Passes, also for threads and system randomness, and in `rules` |
| The [2-of-3 AP delay](simulation.md#numbers) gives exactly 10 ticks | Passes |
| Wrong values, unknown fields and broken links in [data files](content.md#data-files) name the file and line | Passes |
| Remove the 2,212 build files under `asset-src/raptor/target`, after approval | Done, history unchanged |

## Stage 1 — Turn order

**Build** `rules`, `sim`, first `view` and `filter`, and `tools`. [Ticks](simulation.md#ticks), groups, AP, delay, skips, Rest, undo, deadline as a command, HQ, Infantry and Tank, simple sight, frozen forecast, tick limit.

**Accept**, results on 2026-12-22, Linux only

| Test | Result |
| --- | --- |
| [README exit test](../../README.md#1-prove-the-turn-order): the same commands give the same state and player logs, with ties, removed actors, blocked units and repeated skips | Passes |
| [Repeat test](delivery.md#tests) | Passes after every command, in debug and release builds. A stored fingerprint lets Windows be compared at the end of [stage 3](#stage-3--basic-editor) |
| First hidden twin test | Passes for [written cases](../../crates/filter/tests/shown.rs) and 500 random pairs, plus 15,000 in one longer run. Leaks added on purpose are caught |
| Written cases for ties, hidden actors inside a group, B9 groups, undo locks and Rest M7. M2 follows in stage 4 and M1 in 5a | Pass, in [`crates/sim/tests`](../../crates/sim/tests) |
| A thousand random matches end or reach a limit without error | Passes, plus 15,000 in one longer run. Every undo is also compared with playing the group without that action |

**Left for later stages** An enemy can stand on an HQ without effect until [occupation](../rules/buildings.md#occupation) comes with HQ capture in stage 2. Until 5a an HQ has nothing to do and always skips, and a player without units is out. The simulation refuses terrain with cover or concealment and other units than Infantry and Tank.

**Decided** [B9](../rules/scheduling.md#groups) stays as built, with an exception in the [tick order](../rules/scheduling.md#tick-order).

- **Example** All are due on the same tick, in this order: a Red Tank Blue cannot see, a Blue Tank Red cannot see, a Red Infantry Blue sees. Red's group starts with its Tank and takes the Infantry along, so Blue sees the Infantry act before the Blue Tank. Without the Red Tank, the Blue Tank acts first.
- **Reason** Splitting Red's group would tell Red that a hidden Blue unit exists. The random twin tests avoid this case.

## Stage 2 — Small 3D match

**Build** `session`, `store` and `client`: board, camera, selection, previews, second press, timeline, unit card, End, undo list, turn timer and presets, shared-device handoff with playback speeds, menu with pause, a simple lobby, HQ capture, saves. Simple [LAN play](online.md#lan-play-for-testing) for playtesting.

**Added at stage 2, by request** Models of the whole roster, buildings and land with variants and animation, a themed [look](client.md#one-look) for menus and match, a settings page, portraits, explosions, water, and [sound](client.md#audio) with marches, effects, voices and sliders, moved here from 6d.

**Decided at stage 2** Internet play waits until after the map editor, so its relay test moved to [stage 6b](#stage-6b--online). LAN play was added instead.

**Risk test first**
- Draw 480 simple units. Make one [game version](client.md#asset-pipeline) of the Abrams and draw 200 of it. **Passes** on 2026-12-22 on the development computer, at 710 and 275 frames a second. On its weak built-in graphics the results were 112 and 50. The [minimum computer](delivery.md#performance-targets) is still to be tested. See the [drawing test](../../examples/drawing/README.md).

**Accept**, results on 2026-12-22, Linux only. The stage is built and waits for the tests by people.

| Test | Result |
| --- | --- |
| Two people finish a match from either side on mouse and keyboard and on a gamepad | **Waits for two people.** A scripted match with real mouse and keyboard input reached HQ capture, with one side only ending turns. A virtual gamepad went through the menus, moves, undo, pause and End |
| Closing the program at any moment never takes back a permanent action | Passes. 1,000 random matches stopped and loaded again, a test that kills the program while it saves, and the game itself killed and continued |
| The next player never sees the last player's private information | Passes in the hidden twin tests with HQ capture and saves, and in pictures of the handoff, pause and timeout. Two people should still try it |
| Sound comes only from what the player sees, and a shared device without headphones plays only music, menus and **Ready** | Passes in tests and in recordings of two scripted matches. **How it sounds waits for a person.** The voices are too robotic and are [remade in stage 3](#voices) |
| Two computers on one home network finish a match. Everything sent to a player passes the hidden twin tests | **Waits for two computers.** Joining, playing, a dropped connection, joining again and leaving work between two windows on one computer. The twin tests pass |

**Left for later stages** Overlay choices, the minimap, the event log, the list of resting units, previews while Waiting, and [remapping and the other settings](#stage-6d--lessons-access-and-finish). Highlights, routes and rings on the board lie flat and must follow the land once units stand on hills. Single trees from `trees.glb` can later stand around the board.

**Decided at stage 2** Blur affects only the player who opened the menu. In a network match the other player's screen stays sharp, and the switch turns the blur off. On one device both look at the same screen, so [M5](../rules/screens.md#menus-and-lobby) stays and the paused board is always blurred.

## Stage 3 — Basic editor

The owner starts play testing with this version, so it must be usable without help, not only testable.

**Build** Crate `maps` and the [editor](../rules/screens.md#map-editor-screens), in this order:

1. **Map files** [Format](storage.md#maps) version 1, the library folder, checks, conversion and refusal of hostile files. The built-in Crossroads becomes such a file, joined by [three more](../rules/maps.md#maps-of-the-game). `session` starts a match from any valid map, a save keeps its exact map, and LAN sends it to the guest, who checks it.
2. **Editing without a window** Steps for painting, placing, owners, resizing, undo and redo, removals with their alert, and automatic backup, all in `maps` with random tests.
3. **Editor screen** Opened from the title screen, inside the game. Map list with new, open, copy and delete, then brushes 1, 3 and 5 wide, line, rectangle and fill, HQ, units and owners, erase, pick, properties, errors that lead to their tile, Save and Test play. Mouse and keyboard first, with every tool on the gamepad too. A page with the [controls](../rules/interface.md) opens from everywhere.
4. **Playing own maps** Choose any map, own or built in, with a picture when creating a shared or network match. Test play returns to the editor with map and undo steps unchanged.
5. **[Economy and buildings](#economy-and-buildings)** Money, construction, production and Radar.
6. **[All units](#all-units)** The whole roster, with water, sonar, and a sea map and an air map.
7. **Windows** Build, test and run everything so far. The only part left, after the owner's first play tests.
8. **[Voices](#voices) and [music mix](#music-mix)** Make the voices less robotic and balance the instruments. This depends on no other part.

| Decided by earlier stages | Effect here |
| --- | --- |
| The simulation knows HQ, Infantry and Tank, and since stage 3 all land | Only these can be played until [all units](#all-units) come. Show nothing in the palette that a match would refuse. Beach waits for water |
| HQs cannot train units before [production](#economy-and-buildings) | A seat without a unit is an error until then |
| Two seats | Two to eight since [up to eight players](#up-to-eight-players) |
| No supply, exits, elevation, water or bridges yet. All land can be crossed on foot, so every HQ can be reached | Their [errors](../rules/maps.md#validation) come with their stage |
| Symmetry, stamps, versions and export | Stay in [6c](#stage-6c--full-editor-and-random-maps) |
| Random maps | A first [generator](storage.md#random-maps) came here at the owner's request: two, four, six or eight seats, turned by half or mirrored so all have the same, with switches for buildings and units. The result opens in the editor like any map, and there it is one step that can be undone. Water, bridges, sites and more seats come with their stages, the rest stays in [6c](#stage-6c--full-editor-and-random-maps) |

### Economy and buildings

Requested during stage 3, so the owner can playtest a whole match with building, economy and units on land, at sea and in the air. Everything that [stage 5a](#stage-5a--economy-and-buildings) lists moves here with its acceptance checks, in this order:

1. **Money** Income, claims, supply, Oil Wells and neutral sites, starting money, and their display.
2. **Buildings** All [facilities](../rules/buildings.md#facilities), capture, damage, repair, the Engineer and construction.
3. **Production** Orders, deployment and upgrades. HQs train Engineers, so a seat may start without units.
4. **Radar** The [scan](../rules/lines.md#radar) and what it reveals until End.
5. **Endings** Elimination, recovery check, stalemate, draw and surrender votes.

Each step adds its tools to the editor and its commands to the random matches and hidden twins.

### All units

Requested with the economy. The whole [roster](../rules/roster.md) moves here from stages 4 and 5b, in this order. The palette and the production lists only ever show what a match accepts.

1. **Ground units** Every weapon type, blasts, a choice between two weapons, and transport by Humvee and Armored Personnel Carrier with their repairs.
2. **Water and ships** Water terrain in matches, map files and editor, coast and Beach, Naval yard, ships, submarines with diving, the [sonar scan](../rules/naval.md#detection), landers.
3. **Aircraft** Flight above other units, Airfield landing and repair, stealth, Transport Copters, the Carrier.
4. **Maps** The [sea map and the air map](../rules/maps.md#maps-of-the-game), and Oil Wells and neutral sites on the maps made before.

Elevation, bridges and overwatch stay in [stage 4](#stage-4--terrain-sight-and-fog), teams in [5b](#stage-5b--air-sea-and-transport). Every step extends the random matches and the hidden twins, above all for cargo, aircraft aboard, stealth, submerged submarines and both scans.

### Up to eight players

Requested for the play test. The map's [seats](../rules/maps.md#seats) are the most that can play, and fewer may.

- **Shared device** The lobby sets how many play, each with a name and a color of their own. The device passes between them.
- **Network** The host's lobby takes one computer for each further seat. Guests see who is there. If one drops out, everybody waits until they are back, as with two. Several people at one of the computers are not possible yet.
- **Editor** Seats go from two to eight. A seat that is taken away leaves its buildings to nobody.
- **Not here** Teams come with [5b](#stage-5b--air-sea-and-transport), so everyone plays for themselves.

### Effects for economy and units

Requested with them: nothing new appears silently or without movement. A step of [economy](#economy-and-buildings) or [units](#all-units) is done only with its animation, particles and sound, using the models and sounds of [stage 2](#stage-2--small-3d-match) where they fit.

| Area | To show and hear |
| --- | --- |
| Economy | Income, spending, an Oil Well claimed, too little money |
| Buildings | Work site and construction, finished, at work, damaged, repaired, captured, collapse, upgrade |
| Production | Ordered, unit ready, deployment out of its building |
| Ground | Every weapon with muzzle flash, flight, impact and blast size, boarding and leaving a transport, repair |
| Sea | Wake, dive and surface, torpedo trail, sinking, landing on a beach |
| Air | Takeoff, landing, rotors and jets, missile trails, bombs, crash |
| Scans | A Radar sweep and a sonar ping over the scanned area, with the contacts they find |

Effects follow the [player's view](client.md#audio) like everything else: an enemy's hidden construction, dive or scan shows and sounds only as far as the rules reveal it. Hidden twin tests cover that.

### Voices

Requested after stage 2: the first voices sound robotic. The [list of voice lines](../../asset-src/audio/VOICE_LINES.md) has the words of each line and a link to its file.

- **Speech** Try more natural voices or livelier delivery, with varied pace, pitch and emphasis. **Requested 2026-12-23** Replace Piper with a better open speech model, such as one from Hugging Face, that runs on the owner's graphics card (Radeon, 24 GB). Keep the existing lines. [VoxCPM2](https://huggingface.co/openbmb/VoxCPM2), Apache-2.0, makes them: `llama serve` runs it on the Radeon through Vulkan, designs each speaker from a description and keeps that speaker for every line. [Qwen3-ASR](https://huggingface.co/Qwen/Qwen3-ASR-1.7B) checks the words. **Decided 2026-12-23** The owner prefers the new voices, wants none of the first ones kept, and left the cast to Claude: 14 speakers for units and one for the general. Use only voices whose license allows a released game, and ask before a paid or outside service.
- **Done 2026-12-23** All 631 files are new, and none of Piper's is left. Speech recognition understood every file, alone and over a march. It only spells some differently (aye, aweigh, brake, hup) and cannot write down glug and bomb bay reliably. Eight lines were reworded because they were misheard. The owner still judges them by ear in a match.
- **Walkie-talkie** A light filter over every voice, the general and foot soldiers included: a narrower sound, a little grit and a short click or hiss at the ends. Do not go overboard. Where filter and clarity conflict, clarity wins.
- **Clarity** Every word is understood at first hearing, also over music and effects. Check each file with speech recognition on this computer against its words, and remake or reword what it gets wrong. The owner decides by ear.
- **List** Made again with the files, so words and links always match.

### Music mix

Requested after stage 2: the instruments of the [marches](../../asset-src/audio/README.md) are not balanced well enough. So far only each whole track has an even loudness.

- Render each instrument by itself, measure its loudness as the ear hears it, and set its level for its part: melody in front, countermelody just behind, then chords and bass, with drums carrying the beat without covering anything.
- No instrument jumps out or disappears, above all piccolo, glockenspiel, whistle, cymbals and tuba. Keep the planned difference between quiet and loud strains.
- Then even out the tracks among each other, so changing from one to the next needs no volume change. No track clips.
- **Done 2026-12-23** The owner compared two tracks and accepted the balance for all. The marches are within 0.1 LUFS of each other and none clips.
- Do it in `music.py` for every track and short piece. Record the measured levels before and after, and let the owner compare two tracks before making all of them.

### Before and after

**Decided at stage 3** Land with cover, Forest, Hill, Mountain, Swamp and Urban, moved here from stage 4, so play tests are not only on open ground. It brings cover, hiding in Forest, highlights that follow the land, and the [sight and fire lines](../rules/lines.md#obstruction) with corners for level ground, which Forest and Mountain need. Elevation, bridges and overwatch stay in stage 4. A match in which nobody can ever act again, such as Tanks shut in by mountains, ends as the first case of a [stalemate](endings.md#stalemate-proof).

**Accept**
- The README exit test passes. Saving and loading leaves the file unchanged.
- Every relevant [error](../rules/maps.md#validation) has a test map. Hostile files are refused.
- A crash loses at most the time since the last backup, and never the saved map.
- Random matches, replays, saves and hidden twins also run on random valid maps.
- Every [voice line](../../asset-src/audio/VOICE_LINES.md) has its words and a working link, passes the speech recognition check or is listed as an exception, and the owner accepts the [voices](#voices).
- Every instrument is within the levels set for its part, tracks are equally loud, and the owner accepts the [music mix](#music-mix).
- The editor follows the [one look](client.md#one-look) and works at 200% text.
- Two people can play a whole match with economy, construction, production, land, sea and air units, Radar and sonar scans. The checks of [5a](#stage-5a--economy-and-buildings) pass.
- Every row of [effects for economy and units](#effects-for-economy-and-units) can be seen and heard in a match.
- Every unit of the [roster](../rules/roster.md) can be placed and played, and matches its tables. Hidden cargo, aircraft aboard, stealth and submerged submarines pass hidden twin tests.
- The game and all tests so far build and run on Windows, postponed from [stage 0](#stage-0--setup).
- The owner builds a map, plays it with another person and lists what bothers them. The [testing register](../GAMEPLAY_CALLBACKS.md) says what to watch.

## Stage 4 — Terrain, sight and fog

**Build** Elevation, bridges, [lines](../rules/lines.md) between heights, last seen map, sightings, contact, overwatch, pauses with **Continue**, threat map and shared [Rest check](information.md#previews-and-threats). Fog setting, minimap, alerts, log, overlays and camera tracking. Editor tools for height and bridges.

**Accept**
- The README exit test passes, with hidden twin tests for board, timeline, previews, camera, minimap, alerts, sound and log.
- Worked examples for corners, barriers, bridge decks and cover match by hand.
- Rest M2 cases pass. The threat map covers every enemy that wakes an actor and never misses what a visible enemy could do by itself over known terrain.

## Stage 5a — Economy and buildings

**Moved** The owner asked for this at stage 3, so it is [built there](#economy-and-buildings). What remains is the **Land duel** map and whatever the play tests change.

**Build** Income, claims, supply, orders, deployment, construction, upgrades, capture, repair, Radar, elimination, [recovery](endings.md#recovery-check), [stalemate](endings.md#stalemate-proof), results. Money and supply display, starting money and tick limit presets, draw and surrender votes. Editor tools for buildings, Oil Wells and neutral sites.

**Accept**
- Every order and transfer settles [once](simulation.md#payments-exactly-once) under repeated and interrupted commands.
- [Late deployment](information.md#late-deployments) and Rest M1 cases pass.
- Recovery matches the full search. No proved draw has a winning sequence. Repeat both in 5b with ships, aircraft and transports.

## Stage 5b — Air, sea and transport

**Build** Teams on one device with borders, quick handoff, [map notes](../rules/screens.md#waiting-and-handoff) and signals between people. The **Island duel** map. The units themselves moved to [stage 3](#all-units).

**Accept**
- The whole [roster](../rules/roster.md) is playable and matches its tables.
- Late deployment cases pass between teammates.
- Hidden cargo and aircraft aboard pass hidden twin tests, also with fog off.
- Two people finish a full match on the [Island duel](../rules/maps.md#first-playtest-maps).

## Stage 6a — AI

**Build** [Algorithm](ai.md#algorithm), four levels and personalities, memory, signals, votes, surrender offers, takeover, AI speed and the 1-second wait, AI seats in the lobby, skirmish, replays and AI-only matches, which [use the replay screen](../rules/screens.md#results-and-replays). The **Coast and bridges** and **Eight players** maps, built by hand.

**Accept**
- Changing only hidden facts or seeds the AI does not own never changes its commands.
- Same results on slow and fast computers and with any number of threads.
- Each level wins clearly more than half its matches against the one below. The share is recorded, not fixed yet.
- AI-only matches on all four [first maps](../rules/maps.md#first-playtest-maps) end without stalls. The [normal wait](ai.md#work-budget) target is met.

## Stage 6b — Online

**Build** `net` and `server`: relay, codes, lobby, map transfer, reconnecting, disconnects, idle votes, pauses, late joining, eliminated players' views, the [copy and takeover service](online.md#when-the-host-leaves) beside the relay, host change, spectators and Dedicated Server modes.

**Risk test first**, moved from [stage 2](#stage-2--small-3d-match). Two computers on different home networks exchange messages only through a [relay](online.md#connections-and-codes). If this fails, revisit 13.22 before building further.

**Accept**
- Eight people or simulated clients finish a match with drops, returns, AI takeover and a host change.
- A recording of all traffic to one player contains nothing they may not know.
- In Match mode a changed client gains no hidden information. In player hosting the label appears for everyone.
- Relay restart, host loss mid-action and a 30-day expiry behave as written.

## Stage 6c — Full editor and random maps

**Build** Symmetry, stamps, remaining tools, versions, sharing, [generator](storage.md#random-maps) and fairness comparison. Finish the four first maps with them.

**Accept**
- A thousand seeds per player count give valid maps or a clear refusal.
- The same seed gives the same map on both systems.
- A new map maker builds a playable map without help.

## Stage 6d — Lessons, access and finish

**Build** Three lessons, full settings with remapping, friend-or-foe colors, accessibility, Unit Directory, custom balance values, problem reports.

**Accept, for the first playtest**
- Hidden twin tests cover sound for every event added since stage 2.
- Every **Playtest** item in Rounds 9–13 is done or removed with approval.
- All [targets](delivery.md#performance-targets) are met or accepted, on the minimum computer.
- A full match works with sound off, reduced motion, 200% text and gamepad alone.
- The [testing register](../GAMEPLAY_CALLBACKS.md) has a way to observe each of P1–P20.

## Later stages

| Stage | Accept |
| --- | --- |
| 7 Playtest changes | Each P1–P20 has findings and a decision. No open fault loses a match or reveals hidden information |
| 8 Early access | Finished models with all eight [team shades](../rules/interface.md#players-and-teams), macOS, a [store decision](delivery.md#store-release), relay capacity reviewed, saves kept across updates |
| 9 Full release | [Scenarios and challenges](../rules/ai.md#after-the-first-playtest), balance settled, public lobbies and chat reconsidered |

The campaign follows as an update.

## Main risks

| Risk | Early check |
| --- | --- |
| Hidden information leaks through a forgotten path | Hidden twin tests from stage 1 |
| Eight-player AI is too slow | Measure searches at stage 4, full gaps at 6a |
| Models are too detailed for large matches | Stage 2 drawing test |
| Relay is unreliable or costs more | Connection test at the start of stage 6b, review before stage 8 |
| Bevy updates cost time | Update only between stages, and only the client uses it |
| Stage 6 is too large | Parts end separately. Moving anything past the first playtest needs approval |
