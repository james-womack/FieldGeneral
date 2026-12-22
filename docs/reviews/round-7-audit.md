# Round 7 consistency audit

[Resume](../INDEX.md#resume) · [Round 7 decisions](../rounds/07.md) · [Prior audit](round-6-audit.md)

**Complete.** D1 approved. D2–D5 apply existing rules. No open decisions. Written scenarios only. No playtest results.

## Decision

**Major D1** — No rule said what opponents know after an unseen Engineer clears a forest or finishes a building. **Approved:** each player keeps the [last seen state](../rules/visibility.md#observation) of terrain and buildings. Previews use it and moves resolve on the actual board. This extends unit markers and covers unseen capture, damage and destruction. Live updates were declined because they expose hidden work.

## Findings

- **Major D2** — [Construction funds](../rules/buildings.md#construction) lacked three outcomes. Death before first commitment releases the full reservation, since nothing was charged. A half refund from destruction arrives before the recovery check. Elimination discards the remainder like unit orders and it stays [spent](../rules/results.md#totals).
- **Minor D3** — [B2](../rules/victory.md#draws) already considers every legal sequence but its list omitted construction, clearing, demolition and upgrades. An Engineer able to open a winning route prevents the draw. Endless Radar scans or cancellations alone do not.
- **Minor D4** — [Forecast](../rules/visibility.md#forecast) and [spotting](../rules/lines.md#detection) named only units. B9 groups and 7.18–7.19 require buildings too. A visible enemy producer's 12/10/8 ticks permit inference about AP spent, as with units. Its orders stay private.
- **Minor D5** — Two playtest rows had text outside the table that did not render. Restored.
- **Playtest P8** — [Buildings on exits](../playtesting/economy.md#construction). [7.36](../rules/deployment.md#exits) excludes enemy and neutral sites, so cheap construction can close every exit. At zero units this eliminates a player with a working producer.

## Trace results

| Check | Result |
| --- | --- |
| C1 Opening and cooldowns | Consistent. All group payments precede checks. Spending 2/1/0 AP gives 12/10/8. A full queue still allows upgrade or cancellation. A revealed target never reopens a skip. Radar always has a legal scan, so it never skips automatically. Prompts and timer growth are already [tracked](../playtesting/initiative.md). |
| C2 Engineer work | D1 and D2. Otherwise consistent. Reserved funds block a second project or gift. Undo restores all, a missed finish refunds half once and terrain waits for the second commitment. |
| C3 Ownership and damage | Consistent. Release at zero acts that tick, capture at zero starts a full delay. HP and tier survive neutralization, orders do not. An occupied site can be destroyed by fire but not demolished, since the occupier holds the Engineer's tile. |
| C4 Supply and survival | D3. City 15 adds 8 to reach 200. Losing one of 16 Cities changes nothing, losing one of 15 drops capacity to 192. The HQ funds recovery but needs a separate operational producer and exit. **Superseded by 10.3** ([J1](round-10-audit.md#findings)), since [HQs now train Engineers](../rules/buildings.md#facilities). |
| C5 Placement | Consistent, with P8. Maximum delivery never displaces the earliest order if it has any legal exit, so single-exit priority agrees with 7.38. Group clearance waits for the next batch and never passes the final tick. |
| C6 Fog and combat | D1 and D4. Otherwise consistent. Radar reveals through ridge, forest and deck but grants no shot through solid obstacles. Contacts end with the group and leave markers. Structures and occupants take damage separately. |

Keep [P6](../playtesting/economy.md#construction) and [P7](../playtesting/victory.md#building-defense) for playtesting. [Round 8 deferrals](../rounds/08.md) unchanged. No provisional values changed. Next, when requested, [Round 8](../rounds/08.md).
