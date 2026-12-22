# Hidden information

[Index](../INDEX.md) · [R13](../rounds/13.md) · [Fog, forecast and playback](../rules/visibility.md) · [Cue rules](../rules/interface.md#cues-and-hidden-information) · [Teams](../rules/multiplayer.md#teammate-information) · [Privacy](../rules/economy.md#privacy) · [Deployment](../rules/deployment.md) · [Movement](../rules/movement.md) · [Overwatch](../rules/overwatch.md) · [Transport](../rules/transport.md)

The host filters. A client never receives something it must not show, so there is nothing to hide on the client. All items are **Default** unless marked.

## Views

**13.16** For each seat the `filter` crate builds a **view** from the true state and turns events into **shown events**. Screens, sound, camera, minimap, log, previews and AI use only these.

- **Viewer handles** replace true IDs. Each viewer numbers things in the order they first see them, so gaps reveal nothing. An enemy seen again keeps its handle, since seeing [that enemy again](../rules/visibility.md#observation) clears its marker.
- Messages carry no true IDs, tick stamps, counts or reasons that the player may not know. Shown events are numbered per viewer without gaps.
- A view is built by copying allowed facts in, never by removing secret ones. A newly added field is therefore hidden until someone allows it.
- [Teammates](../rules/multiplayer.md#teammate-information), [fog off](../rules/multiplayer.md#match-settings), eliminated players, [spectators](online.md#spectators) and [AI-only watchers](../rules/ai.md#maps-and-test-play) each have their own rule set in this one place.
- A returning player gets the view **as last shown to them**, with its frozen forecast, then their due events. Building it from the present true state would reveal [held deployments](#late-deployments), hidden ticks and moves not yet committed (**[N7](../reviews/round-13-audit.md#findings)**).
- On a shared device the session keeps every view and hands the screen only the one in control.

## Release

**13.17** Each shown event waits in the viewer's queue on the host until its release time. Held items are not sent early, since a changed client could read them.

| Release | Used for |
| --- | --- |
| At once | Your own actions, a [teammate's live turn](../rules/multiplayer.md#teammate-information), [capture warnings](../rules/buildings.md#capture), eliminations and disconnects |
| Once resolved | An opponent's permanent action and the moves it [depends on](../rules/visibility.md#playback) |
| On commitment | An opponent's [reversible actions](../rules/visibility.md#playback), with only the parts visible when they happened. Undone ones are deleted from the queue |
| At the next [forecast refresh](../rules/visibility.md#forecast) | Countdowns, ticks left, your own and teammates' deployments, finished or blocked orders, vote expiry, and AI takeover shown to opponents |
| On your next control | [Money received](../rules/economy.md#privacy) |
| After **Ready** | Everything on a [shared device](../rules/screens.md#waiting-and-handoff) |

- The **frozen forecast** is stored per viewer. It is rebuilt only when an activation visible to that viewer begins. Between refreshes a visible change edits only its own entry.
- During hidden turns the host sends nothing. Regular connection checks run on a fixed beat that never depends on play.
- An opponent's finished move goes out in one piece without the mover's pauses.

## Late deployments

**13.18** ([M8](../reviews/round-12-audit.md#findings)) A deployed unit has two times: when it exists and when its owner is shown it.

1. The simulation places it at its true tick. It gives sight, can be attacked and counts for [recovery](../rules/victory.md#recovery) from then on.
2. The deployment, everything seen through it and the changed supply and queue go into the **At refresh** queues of its owner and each surviving teammate (**[N3](../reviews/round-13-audit.md#decisions)**). Each queue empties at that player's own refresh. Opponents who see the tile are shown it at once, as any visible event.
3. If a visible event depends on the unit, such as an attack on it or something only it sees, release held items in true order up to that deployment, then the event. With two held, an event that needs only the first leaves the second held. One that needs the second shows both, since the order must stay true.
4. Otherwise release all of it together at the next refresh.

Everything held is part of the save, and so of the copy a new host receives. Shown events are numbered for each viewer, so after a host change nobody gets one twice. [AI](#ai-observations) receives it at the same time as a person would.

## Previews and threats

**13.19** Movement, attack, sight and threat previews run in the client from its view, with the same `rules` calculations the simulation uses. A preview treats unknown things as absent and never asks the host, so not even a delay gives a hint.

**One threat calculation** serves the [threat map](../rules/interface.md#previews-and-overlays) and the second [Rest](../rules/scheduling.md#rest) check (**M2**). It takes the owner's known board and one visible enemy. For each weapon it returns the tiles that enemy could attack on its next activation, and separately the tiles it could enter, following [12.24](../rules/interface.md#previews-and-overlays).

- The threat map adds up the results for every visible enemy.
- Rest counts only weapons that could [legally hit](../rules/interface.md#previews-and-overlays) that actor, plus enemies that could enter to occupy it. The threat map shows neither limit, so the two results are not equal.
- The simulation stores which visible enemies threatened an actor when its activation ends. For a skipped or resting actor that is the group opening, not the later commit. An enemy that a grouped ally reveals during the same group is therefore still new next time and wakes it (**[N18](../reviews/round-13-audit.md#findings)**). At the next group opening a new one wakes it. The simulation passes in the side's stored knowledge, never the true board.
- Work it out once per side at an opening. Store it only for seats with a human player, returning or present, since AI never uses Rest.
- A test runs both uses on the same position. Every enemy that wakes an actor must also be on the threat map or able to enter its tile.

## AI observations

**13.20** An AI seat receives the same view and shown events, released at the same times, as a person in that seat. It sees nothing of the clock, true IDs or seeds other than its own. The [`ai` crate cannot name](platform.md#boundaries) the true state.

A teammate's signal reaches it only at a group start or between its actions, in recorded order. An overrun or timeout reaches it only as the end of its group.
