# Motion, accessibility and sound

[Index](../INDEX.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Match interface](interface.md) · [Screens and notices](screens.md) · [Fog](visibility.md) · [Interface tests](../playtesting/initiative.md#presentation-tradeoffs) · Built by [Client](../architecture/client.md), [Online play](../architecture/online.md), [Simulation](../architecture/simulation.md)

All numbers are provisional. Items marked **Default** were proposed without asking and approved for playtesting in the [Round 12 audit](../reviews/round-12-audit.md#decisions). [Cue rules](interface.md#cues-and-hidden-information) **12.1–12.2** apply throughout.

## Motion

**12.32 Default** Animations are short at Normal speed.

| Animation | Length |
| --- | --- |
| Move | About 0.25 seconds per tile, 4 seconds at most for a whole move |
| Attack with its result | 1.5–2.5 seconds |
| Destruction | About 1 second, then the tile is clear |
| Capture, building, repair or deployment | About 1 second |

- Length depends only on what the viewer sees. An [indirect hit on hidden units](combat.md#blasts) looks and lasts the same as one on empty ground, and a unit that leaves sight ends its animation at its last seen tile.
- Opponents see a [committed action](visibility.md#playback) only after it has fully resolved, played in one piece without the mover's pauses. They cannot tell where the mover stopped to look. This includes a defender whose [overwatch](overwatch.md#reaction) fired. It needs no input, so its owner sees the move and shot together right after the move resolves, and their cards and timeline change only then (**[M9](../reviews/round-12-audit.md#findings)**). Teammates of the mover watch live.
- On your own turn the next order can be given as soon as an action resolves, without waiting for its animation. The order skips the rest of that animation but never a [sighting](movement.md#sightings), contact or [overwatch](overwatch.md#reaction) pause, which must finish or be [continued](#motion) first (**[M10](../reviews/round-12-audit.md#findings)**).

**12.33** During those pauses the moving player gets a **Continue** button, after 1 second for a sighting or contact, or once every overwatch shot on that step has shown its result. Without input the pause runs its full length. Continuing only ends the pause. The move goes on along its route, or stays ended after contact, and the [turn timer](commitment.md#deadline) starts again. Watching teammates cannot continue for the mover. **[P17](../playtesting/initiative.md#presentation-tradeoffs)** tracks missed information.

## Playback

**12.34** Three speeds, **Normal**, **Fast** and **Instant**, and a skip button work the same everywhere.

| Watching | Speed set by | Skip |
| --- | --- | --- |
| Opponents' turns and [handoff replays](visibility.md#playback) | Each viewer, at any time, for their own screen | To the end of what has been committed |
| [Teammates'](multiplayer.md#teammate-information) live turns | Runs in real time | A button catches up to the present |
| AI turns alone or [AI-only](ai.md#maps-and-test-play) | The player or watcher, at any time | Yes |
| AI turns online or on a shared device | The [host](ai.md#pace), in the lobby. Inside a handoff replay, the viewer | Online, only your own view. On a shared device, the AI turn itself |
| [Replays](results.md#summary) | Each viewer | Any point on the timeline |

- **Default** Fast plays about three times as quickly. Instant shows only results, each marked briefly on its tile.
- After a skip or Instant, [Since your last turn](interface.md#match-screen) opens as a short list that can be dismissed.
- Speed never changes rules, results or the [1-second wait](ai.md#pace), and your own viewing speed is never shown to other players.

**12.35** Online, your [turn timer](commitment.md#deadline) starts when your playback ends or is skipped, and after 20 seconds at most (**provisional**). This extends the [shared device rule](visibility.md#playback).

- You can act at once. Your first order skips the rest of the playback.
- The 20 seconds cover everything still to be shown when your group begins. Empty playback starts the timer at once.
- Others keep seeing **Waiting** or your live turn as usual, and no opponent is told that you are still watching. A longer wait is the same [hint](visibility.md#forecast) a human's thinking gives.
- The [idle clock](multiplayer.md#idle-turns) also starts only then.
- **[M11](../reviews/round-12-audit.md#findings)** A [disconnect](multiplayer.md#disconnects) or [agreed pause](multiplayer.md#agreed-pauses) freezes the 20 seconds with the turn timer. Reconnecting continues with what was left, never a fresh 20 seconds. If AI takes over first, playback ends and its turn timer starts at once, since AI needs no playback. A player who takes back control gets the normal playback and limit at that group.
- **[M11](../reviews/round-12-audit.md#findings)** The [1-second wait](ai.md#pace) comes before your group begins, so it never uses up the 20 seconds.

## Accessibility

**12.41 Default** Text and panels scale from 80% to 200% separately from the board. Nothing is cut off at 200%. Panels wrap or scroll instead. Body text starts at a size readable on a small laptop and on a television with a gamepad. A high-contrast setting darkens panel backgrounds and thickens outlines, markers and overlays.

- Every overlay uses a pattern as well as a color, so sight, range and threat stay distinct for every kind of color vision. See [emblems and borders](interface.md#players-and-teams).
- The yellow [skip](scheduling.md#groups) highlight also has an icon and a log entry for its owner.

**12.42 Default** Reduced motion replaces camera travel with a short fade, removes shake, flashes and idle movement, and shows a move as its path and end tile. It can be used at any speed. The same events appear in the same order for the same viewer, and [pauses](#motion) keep their lengths. No effect flashes more than three times a second in any mode.

**12.43 Later, default** Touch, screen reader support and one-handed play beyond remapping. Keep them possible by giving every control and tile a text label, never relying on hover, and allowing toggles in place of holds from the start.

## Sound

**12.53** Music is a steady playlist of marching band tracks that ignores what happens in the match, with short pieces for the result screen. Menus have their own march. **Changed at stage 2** from calm tracks, by request. Besides marches made for the game, the playlist has new arrangements of [old army tunes](../../asset-src/audio/README.md#old-tunes) of several countries, all free of copyright. Revisit after the first playtest through **[P19](../playtesting/initiative.md#presentation-tradeoffs)**. Any later reactive music must follow the [cue rules](interface.md#cues-and-hidden-information).

**12.54 Default** Environmental sound comes from the terrain near the camera, using the [last seen map](visibility.md#observation), so an unseen change is never heard. Effects play only for events the viewer sees, placed where they happen on screen.

- [Incoming indirect fire](combat.md#targeting) from a hidden shooter sounds from its impact, the same from every direction and for every weapon with the same visible effect. No distant launch is heard.
- Fire at a tile that looks empty always sounds like an [empty hit](combat.md#blasts), whatever was there.
- No engine, footstep or water sound comes from an unseen unit.
- A shot from a shooter in sight sounds like its kind of weapon. Impacts sound alike for all weapons with the same visible effect.
- **Added at stage 2** The player's own units answer with a short, campy [line](../../asset-src/audio/VOICE_LINES.md) over a light walkie-talkie, clear at first hearing, when chosen, when they get an order and after a kill, and the general comments on alerts. Each kind of unit has at least 10 lines for each of being chosen, moving and attacking, some shared with its crew type, and all of them come before one repeats. At most one voice speaks at a time. A line never tells more than the screen.

**12.55 Default** A few distinct alert sounds: your turn, new sighting or contact, capture started on your building, your loss, a vote or signal, an error, and time running low at 10 seconds. Each has a visible form (**12.2**) and follows the same timing as its [alert](interface.md#match-screen).

- Everything together, music, environment, effects, voices, alerts and menus each have a volume slider under **Sound** in the [settings](screens.md#menus-and-lobby). Your turn can also flash the window or taskbar while the game is in the background.
- The low-time sound plays only for the player whose timer it is, and for teammates watching live.
- An error sounds the same whatever its cause.

**12.56** When opponents share a device, play only music, menu sounds and **Ready** screen sounds. Buttons used during a turn are not menu sounds and stay silent. Turns, [handoff playback](visibility.md#playback) and alerts stay silent, with every cue on screen. A headphones setting, in the lobby and the match menu, brings back full sound for everyone on that device.

- One human against AI always gets full sound. Voices count as full sound. Teammates sharing a device without a human opponent get it too, except for [private](economy.md#privacy) purchases, orders and transfers.
- The rule never depends on what an opponent could see, since a sound that did would tell the current player they were being watched. Controller vibration stays off whenever opponents share a device, even with headphones, since others can hear or feel it. Elsewhere only the controller in control vibrates (**[M16](../reviews/round-12-audit.md#findings)**).

**12.57 Later, default** No text or voice chat in the first playtest. Teammates use [signals](ai.md#teamwork), and players can talk in their own apps. Reconsider together with public lobbies (**9.33**).
