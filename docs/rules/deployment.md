# Deployment

[Index](../INDEX.md) · [R2](../rounds/02.md) · [R4](../rounds/04.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [R10](../rounds/10.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Maps](maps.md) · [Economy tests](../playtesting/economy.md) · Built by [Simulation](../architecture/simulation.md), [Hidden information](../architecture/information.md), [Ending checks](../architecture/endings.md)

## Exits

**7.34** Ground units deploy only onto orthogonally adjacent legal ground using normal [terrain and elevation limits](terrain.md). Naval units use orthogonally adjacent [water surface](naval.md#navigation), including surfaced submarines. No diagonal or on-producer placement for either. Require vacancy in the destination slot, independent of other layers. Placement is neither a move nor an [overwatch trigger](overwatch.md#reaction) and grants no [claim](economy.md#claims).

**7.35** Aircraft first use the Airfield's vacant ground slot, parked. If blocked use the vacant airborne slot directly above that same Airfield. If neither is available hold the order. Require an operational Airfield in either case. Airborne placement is not a takeoff. A subsequent [takeoff](aircraft.md#flight) from parked follows normal interception.

**7.36** On ground, allow empty terrain and own buildings with a free ground slot, excluding other players' and neutral buildings. A site changing owner may unblock an exit. No displacement. Neither an enemy nor a neutral site can be taken by deployment.

**7.37** Optionally mark one preferred adjacent exit on each ground or naval order at purchase. Store privately with that order through waiting, suspension and retries. It reserves nothing. Ignore temporary occupancy when setting a preference and use [owner information](production.md#orders) only. If absent or unavailable, fall back automatically in map north, east, south, west order as in [routing](movement.md#routing). No extra AP, movement, future commands or prompt. Aircraft keep their fixed priority.

## Batch

1. Resolve [independent changes](scheduling.md#tick-order) including simultaneous production completions together. Evaluate finished orders on the resulting board, ownership, operations and [supply](supply.md#over-capacity). Include previously blocked orders newly eligible. Exclude removed orders. Event listing order cannot affect eligibility.
2. Automatically deploy in that batch if operational, total supply fits and a legal exit is available. Resolve competing placements first. No input or producer activation required. Convert reservation to living usage, advance [queue](production.md#queue) and start [full first delay](scheduling.md#delay) at actual deployment (6.42).
3. Check victory once after all placements, including new living units. Undeployed orders remain active, potentially enabling [recovery](victory.md#recovery) but never living units.

When a **group** clears a blocker for an already finished order, retry automatically in the **following tick's** independent batch even without actors. Use committed changes to occupancy, supply or suspension. No retry from undo. Same-tick groups still act first. Recheck order existence and eligibility. Never double deploy or retry beyond the inclusive final tick. A scheduled attempt alone cannot prevent defeat or stalemate.

If [original HQ removal](victory.md#elimination) releases a producer or exit at group end, count the release for recovery at that check. An [activation frozen at zero](buildings.md#occupation) can rejoin this tick after results, but its finished order still waits for the next batch. No second batch on this tick. On the [last tick](victory.md#draws) resolve due placements before groups. Later releases can preserve survival without placing a unit before the limit.

## Contention

For a single available exit where eligible orders cannot both deploy, earliest production completion wins across owners. At equal completion use [seeded priority](scheduling.md#tick-order) from match seed, current batch tick and stable producer ID, ignoring speed. Never reveal hidden contenders through messages. Losing orders retain original completion tick, active slot, payment and reservation.

**7.38** Allocate across the whole batch using actual legal [exits](#exits), one order per vacant slot. Maximize the number delivered. Among equally large sets, prefer delivery of the earliest priority order where sets differ, using the same completion and seeded priority above. For the chosen set, give each order in priority order its highest-ranked exit that still permits all remaining deliveries. A shared ground slot assigned to another delivery can force airborne fallback. An older order may miss its preference to let two deploy.

Keep [recovery](victory.md#recovery) independent of preferences. Test all legal slots and guaranteed clearances, never voluntary movement by another player. Count an open contested exit for each until assignment, then reassess on the resulting board. Hidden contention can affect placement but never previews or explanations.
