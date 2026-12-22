# Round 12 consistency audit

[Resume](../INDEX.md#resume) · [Round 12 decisions](../rounds/12.md) · [Prior audit](round-11-audit.md)

**Complete.** M1–M6 decided. M7–M19 apply existing rules. No open decisions. Written scenarios only. No playtest results.

## Decisions

| Finding | Question | Status |
| --- | --- | --- |
| Major M1 | When should [Rest](../rules/scheduling.md#rest) give way by itself? With zero units a resting producer could close its group and lose the chance to order or cancel for up to 24 ticks. A resting capturer or Engineer would lose its second step | **Approved:** ignore Rest [with no living units and for an unfinished second step](../rules/scheduling.md#rest), and end it on unloading. Adds to 12.17 |
| Major M2 | Should Rest also wake for enemies the side sees? It wakes only on the actor's own detection, and most buildings see 1 tile | **Approved:** [visible threats](../rules/scheduling.md#rest) wake it too. Adds to 12.17. Own detection only and any new enemy were declined |
| Minor M3 | When should the [capture warning](../rules/buildings.md#capture) appear? Shown at once, it can tell a waiting owner that a hidden group just ended | **Decided:** [keep it at once](../rules/interface.md#match-screen) and accept the hint. No revision. Waiting for the next refresh was declined |
| Minor M4 | How should the [eight colors](../rules/interface.md#players-and-teams) stay clear of the unit paint? Green is fairly close to olive, and black nearly matches the dark recesses | **Decided:** [keep all eight](../rules/interface.md#players-and-teams) and give team patches and emblems a thin light edge. White for black and teal for green were declined |
| Major M5 | Can a player alone against AI stop the turn timer from the menu? The timer rule had no pause for matches on one device | **Approved:** the [menu pauses](../rules/screens.md#menus-and-lobby) every match on one device, including shared ones, with the board covered. Adds an exception to the [timer rule](../rules/commitment.md#deadline). Pausing only alone against AI, and never pausing, were declined |
| Minor M6 | Which other **Default** and **Applied** items need changes? | All approved for playtesting except two. **Decided:** [map notes](../rules/screens.md#waiting-and-handoff) can be private or shared with the team as fixed icons. The [End button](../rules/interface.md#orders) shows a count and never asks, replacing the End question |

## Findings

- **Major M7** — [Rest](../rules/scheduling.md#rest) left gaps. A resting member can be woken only if it had an apparent action at the opening. Resting members count toward the timer like skipped ones. After 24 ticks the next group ignores Rest but still needs an apparent action. With fog off, "own detection" had no meaning, so it follows overwatch (H8).
- **Major M8** — A deployment during hidden turns put the new unit and its sight on screen at once while its alert waited, which showed that ticks had passed. The [unit, its sight and its alert](../rules/visibility.md#forecast) now appear together at the refresh, or just before a visible event that needs them. Its real sight still starts at the actual tick. Money and supply on screen wait for their alert too, and one changed timeline entry no longer refreshes the rest.
- **Minor M9** — No conflict on overwatch. The [reveal](../rules/overwatch.md#reaction) is for the mover, and the defender gives no input. [12.32](../rules/presentation.md#motion) now says the defender sees move and shot together once the move resolves. A live view would show the mover's pauses.
- **Minor M10** — No conflict between early orders and [finishing an action](../rules/scheduling.md#rest) before switching, since only animation is cut. The text now says an order never skips a pause. **Continue** after contact no longer implies that the move goes on.
- **Major M11** — [12.35](../rules/presentation.md#playback) did not cover interruptions. Pauses freeze the 20 seconds, reconnecting never refills them, and AI takeover ends playback and starts the timer. The idle clock and 1-second wait were already consistent.
- **Minor M12** — [Votes](../rules/screens.md#votes-and-notices) matched H5 and L6 except for the 24-tick wait before a new proposal, late votes and who sees the tray. **Closed** never says why.
- **Major M13** — The [threat map](../rules/interface.md#previews-and-overlays) promised never to miss a visible enemy's reach but did not mention takeoff, second weapons, submarine state changes, the costly step, 1 AP units or hidden spotters. All added. Passengers add nothing and are never hinted at.
- **Minor M14** — [Second press](../rules/interface.md#orders) listed every repair. Boarding, unloading and repairs of units are permanent. An Engineer's repair of a building affects no other unit, so under the [undo rule](../rules/commitment.md#dependencies) it can be undone and takes one press.
- **Major M15** — The [End warning](../rules/interface.md#orders), now a count (M6), used legal actions, which could reveal a hidden blocker. It now uses the opening check. It also leaves out resting members and those that could only cancel an order, which would have counted almost every turn. Undo reasons were consistent.
- **Major M16** — The headphones setting also brought back [vibration](../rules/presentation.md#sound), which others at the table can hear or feel. It now stays off when opponents share a device. In-turn buttons are silent too. The 12.55 alerts were already covered.
- **Major M17** — During AI turns between [teammates on one device](../rules/screens.md#waiting-and-handoff), nobody is in control, but the board kept the last player's balance and orders. They are now hidden until **Ready**.
- **Minor M18** — [AI speed](../rules/presentation.md#playback) did not say who controls AI turns inside a handoff replay, or what a skip does on a shared device. "Never shown to other players" now means your own viewing speed, since the lobby shows AI speed.
- **Minor M19** — The [model guide](../../asset-src/MODEL_GUIDE.md) used an orthographic view and four colors. It now checks mild perspective from four directions. Colors follow M4. The Raptor example still uses its orthographic camera, and no model or code was changed.

## Trace results

| Check | Result |
| --- | --- |
| K1 Rest | M1, M2 and M7. Otherwise consistent. A disconnected player whose actors all rest starts no pause until a group opens, within 24 ticks at the latest. AI takeover ignores Rest. Stalemate and recovery still count resting actors. |
| K2 Cues online | M3, M8 and M9. Otherwise consistent. Camera, minimap, log, sound and lost sight use only what the viewer sees at event time. |
| K3 Cues on a shared device | M16 and M17. Otherwise consistent. Alerts, camera and log wait for **Ready**, and the cover screen is the same for every handoff. |
| K4 Cues for teammates | M9 and M17. Otherwise consistent. Live turns, stances and pending work show. Orders, purchases and transfers stay private. |
| K5 Cues with AI | M18. Otherwise consistent. An AI's own pauses show only to its teammates, and Waiting never says that an AI is thinking. |
| K6 Cues with fog off | M7. Otherwise consistent. Balances, orders, cargo and aircraft aboard stay hidden, with Waiting still used for them. |
| K7 Orders, undo and pauses | M10, M14 and M15. Otherwise consistent. Every action given a second press is permanent, and lock reasons use known facts only. |
| K8 Timers and playback | M5 and M11. Otherwise consistent. With the timer Off, the idle clock starts after playback, within 20 seconds. |
| K9 Votes and notices | M12. Otherwise consistent. Elimination names only the player, and an idle vote never names someone on a hidden turn. |
| K10 Previews and threat map | M13. Otherwise consistent. Every preview uses the last seen map, and none reacts to a hidden occupant. |
| K11 Colors and models | M4 and M19. Otherwise consistent. Four border styles cover every split of eight players, since a team of one needs none. |

Keep [P1–P19](../GAMEPLAY_CALLBACKS.md) for playtesting, with [P16 and P18](../playtesting/initiative.md#presentation-tradeoffs) extended. Preserve [D1](../rules/visibility.md#observation), [B2](../rules/victory.md#draws) and [B9](../rules/scheduling.md#groups). No existing values changed. Shades for orange, yellow, pink and black are still to be picked. Next, when requested, [Round 13](../rounds/13.md).
