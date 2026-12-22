# Fog, timeline and playback

[Index](../INDEX.md) · [R1](../rounds/01.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [R9](../rounds/09.md) · [R10](../rounds/10.md) · [Maps](maps.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Initiative tests](../playtesting/initiative.md) · Built by [Hidden information](../architecture/information.md), [Tests](../architecture/delivery.md), [Online play](../architecture/online.md), [Simulation](../architecture/simulation.md)

## Observation

**9.2** In team play, sight means sight [shared by the team](multiplayer.md#teams) throughout this topic. **9.15** A [match setting](multiplayer.md#match-settings) can turn fog off before the start.

On losing sight, immediately remove the enemy's forecast entry and tooltip. Leave a static marker at its last observed tile. Hidden movement, activation or destruction never updates it or reveals a schedule. Clear only on seeing that enemy again or confirming its absence there. Seeing terrain alone cannot clear a potentially concealed occupant.

**[D1](../reviews/round-7-audit.md#decision)** Each player keeps the last seen terrain and building state of every tile, including existence, owner and damage, until seeing it again. Unseen [clearing, construction](buildings.md#construction), capture, damage, destruction and neutralization change nothing on that map and give no cue. Owners always know their own buildings. Previews use the remembered map. Movement, sight and combat resolve on the actual board, so real costs can differ. [Capture warnings](buildings.md#capture) and elimination notices stand. **10.5–10.6** That map starts with [all terrain and sites as placed](maps.md#knowledge-at-match-start), plus a marker for each enemy starting unit not in sight (**[J16](../reviews/round-10-audit.md#decisions)**).

## Forecast

Show only order and [groups](scheduling.md#groups) on the timeline. Each visible unit or building, including enemies and individual group members, is hoverable. Enemy [aircraft aboard a Carrier](aircraft.md#carrier) count as hidden. Show only two labeled numbers, Remaining ticks and Speed. No bars or tick segments. Undiscovered enemies can preempt visible actors without appearing.

Freeze countdowns per observer through hidden activations, even on reopening a tooltip. Refresh together when the next activation visible to that observer begins. Use accurate order and ticks at normal refreshes even when unseen actions changed visible recovery. Allow inference. Hidden actions never cause early refreshes or disclose actors, timestamps, AP breakdowns, reasons or replay cues.

**[M8](../reviews/round-12-audit.md#findings)** A player's own [deployment](deployment.md#batch) during hidden turns would also show that ticks have passed. The unit exists and gives sight from its actual tick, but its owner is shown it, what it sees, and any change in supply or queue only at the next refresh. If the owner sees an event through that unit or an attack on it sooner, show the deployment first, then the event. Always keep the true order. **[N3](../reviews/round-13-audit.md#decisions)** The same applies to each surviving teammate at their own next refresh, since they [share its sight](multiplayer.md#teams). See [how they are held](../architecture/information.md#late-deployments).

Online, show steady neutral **Waiting** between all turns, with the [board still visible](screens.md#waiting-and-handoff) (**12.36**), except during a [teammate's live turn](multiplayer.md#teammate-information) (**9.9**). No hidden player identity, turn timers or restarts between consecutive hidden activations. Elapsed time may suggest activity. Matches with AI use one [fixed wait](ai.md#pace), online or not (**11.7**), which an AI takeover starts only after it has been shown (**[L3](../reviews/round-11-audit.md#findings)**).

## Playback

Keep reversible movement private from opponents. [Teammates](multiplayer.md#teammate-information) see it live. On commitment mid-group, End or timeout, show each opponent only portions visible to them when they occurred. Include earlier dependent moves before their effects. Undone moves leave no trace in views or logs. Filter [Engineer work](buildings.md#construction) and [Radar contacts](lines.md#radar) by detection at the time.

For local human handoffs, hide board and all private UI before naming the next player, even if their acting unit was hidden. Wait for **Ready** before revealing their view. Replay committed events since their previous control, filtered by visibility at event time. Omit hidden intervals and undone actions. Allow skipping, bypass empty replays and start the timer only afterward. Online the timer also waits for [playback](presentation.md#playback), up to a limit (**12.35**). [Post-match access](results.md) is separate.

**9.36** Between consecutive [teammates](multiplayer.md#teams) on one device, keep the board visible. Hide private orders and purchases, name the next player and wait for **Ready** before starting the timer. Replay only visible enemy events the team has not yet been shown. If an enemy human had control in between, use the full handoff above.
