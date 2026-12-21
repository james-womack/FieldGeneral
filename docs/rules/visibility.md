# Fog, timeline and playback

[Index](../INDEX.md) · [R1](../rounds/01.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R9](../rounds/09.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Initiative tests](../playtesting/initiative.md)

## Observation

On losing sight, immediately remove the enemy's forecast entry and tooltip. Leave a static marker at its last observed tile. Hidden movement, activation or destruction never updates it or reveals a schedule. Clear only on seeing that enemy again or confirming its absence there. Seeing terrain alone cannot clear a potentially concealed occupant.

## Forecast

Show only order and [groups](scheduling.md#groups) on the timeline. Each visible unit, including enemies and individual group members, is hoverable. Show only two labeled numbers, Remaining ticks and Speed. No bars or tick segments. Undiscovered enemies can preempt visible actors without appearing.

Freeze countdowns per observer through hidden activations, even on reopening a tooltip. Refresh together when the next activation visible to that observer begins. Use accurate order and ticks at normal refreshes even when unseen actions changed visible recovery. Allow inference. Hidden actions never cause early refreshes or disclose actors, timestamps, AP breakdowns, reasons or replay cues.

Online, show steady neutral **Waiting** between all turns. No hidden player identity, turn timers or restarts between consecutive hidden activations. Elapsed time may suggest activity.

## Playback

Keep reversible movement private. On commitment mid-group, End or timeout, show each opponent only portions visible to them when they occurred. Include earlier dependent moves before their effects. Undone moves leave no trace in views or logs.

For local human handoffs, hide board and all private UI before naming the next player, even if their acting unit was hidden. Wait for **Ready** before revealing their view. Replay committed events since their previous control, filtered by visibility at event time. Omit hidden intervals and undone actions. Allow skipping, bypass empty replays and start the timer only afterward. [Post-match access](results.md) is separate.
