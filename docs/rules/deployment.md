# Deployment

[Index](../INDEX.md) · [R2](../rounds/02.md) · [R4](../rounds/04.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [Economy tests](../playtesting/economy.md)

## Batch

1. Resolve [independent changes](scheduling.md#tick-order) including simultaneous production completions together. Evaluate finished orders on the resulting board, ownership, operations and [supply](supply.md#over-capacity). Include previously blocked orders newly eligible. Exclude removed orders. Event listing order cannot affect eligibility.
2. Automatically deploy in that batch if operational, total supply fits and a legal exit is available. Resolve competing placements first. No input or producer activation required. Convert reservation to living usage, advance [queue](production.md#queue) and start [full first delay](scheduling.md#delay) at actual deployment (6.42).
3. Check victory once after all placements, including new living units. Undeployed orders remain active, potentially enabling [recovery](victory.md#recovery) but never living units.

When a **group** clears a blocker for an already finished order, retry automatically in the **following tick's** independent batch even without actors. Use committed changes to occupancy, supply or suspension. No retry from undo. Same-tick groups still act first. Recheck order existence and eligibility. Never double deploy or retry beyond the inclusive final tick. A scheduled attempt alone cannot prevent defeat or stalemate.

If [original HQ removal](victory.md#elimination) releases a producer or exit at group end, count the release for recovery at that check. An [activation frozen at zero](buildings.md#occupation) can rejoin this tick after results, but its finished order still waits for the next batch. No second batch on this tick. On the [last tick](victory.md#draws) resolve due placements before groups. Later releases can preserve survival without placing a unit before the limit.

## Contention

For a single available exit where eligible orders cannot both deploy, earliest production completion wins across owners. At equal completion use [seeded priority](scheduling.md#tick-order) from match seed, current batch tick and stable producer ID, ignoring speed. Never reveal hidden contenders through messages. Losing orders retain original completion tick, active slot, payment and reservation. [Round 7](../rounds/07.md) defines spawn locations and multiple exits.
