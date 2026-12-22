# Scheduling and initiative

[Index](../INDEX.md) · [R1](../rounds/01.md) · [R2](../rounds/02.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R10](../rounds/10.md) · [Maps](maps.md) · [R11](../rounds/11.md) · [R13](../rounds/13.md) · [Initiative tests](../playtesting/initiative.md)

## Delay

Units and buildings share a chronological tick schedule. Each has speed, cooldown and a next activation. Faster actors activate proportionally more often before rounding. At speed 100 full expenditure gives base cooldown.

    delay = max(1, ceil(base cooldown × 100 / speed × (1 − discount)))
    discount = maximum discount × remaining AP / starting AP

Combine first, round up once, discard the fraction. Saving all AP gives the maximum discount on Wait or automatic skip. **Provisional** unit maximum 50%. Units use base cooldown 12 with [individual speeds](roster.md#movement-and-tempo). [Income sources](economy.md#payments) also benefit from AP savings.

**7.3 provisional** All buildings use speed 100, base cooldown 12 and maximum discount ⅓. With [2 AP](activation.md#building-budgets), spending 2 / 1 / 0 gives 12 / 10 / 8 ticks. This never speeds up [queue work](production.md#queue).

First activations use zero discount. Starting units and buildings count from tick 0. There is no opening round. [New construction](buildings.md#construction) and [capture](buildings.md#capture) start full building delays at completion. **Revision 6.42** starts the full first delay for new units at [actual deployment](deployment.md#batch), superseding production completion.

## Tick order

1. Enter the earliest due tick. Resolve simultaneous independent scheduled changes as one batch before actors, including production completions and [eligible deployments](deployment.md#batch) after other changes. If events occurred, check victory once after the entire batch even if no actors are due. Stop on a result.
2. Resolve actor groups on that tick with a separate [result check](victory.md#result-order) after each, including on the final tick. Building actions and recurring income use initiative.
3. Default to descending speed, including hidden actors. Only at equal tick and speed derive priority independently from match seed, scheduled tick and stable actor ID. Identical inputs must reproduce the same order. Keep the match seed hidden during play, including from AI, whose [own seeds](ai.md#seeds-and-replays) are separate (**11.5**). [Map seeds and random starts](maps.md#random-maps) never use or reveal it (**10.27**). Priority can vary across ticks without guaranteed alternation. Adding a hidden actor cannot reorder visible actors.

## Groups

**[B9](../reviews/round-6-audit.md#2-same-tick-order)** extends consecutive visible unit groups to include buildings. Group consecutive visible actors with the same tick and controller across both types within one player position. Preserve visible opponent priority and show each handoff. Members retain separate AP and movement budgets. Switch between eligible units and buildings, even starting with a slower member. Share one [deadline](commitment.md#deadline) and one set of [transfer allowances](economy.md#transfers). Record choices for deterministic replay.

A hidden enemy between members waits until the group ends on that tick, then acts if still eligible. One ahead of the whole group retains priority. Forecast, selection, switching and undo match the absent-enemy case for an intervening hidden actor. Revealing it mid-group neither splits nor restarts the group.

**Start all members together**, even unselected ones. Later groups on the tick have not started.

1. Restore budgets, expire old overwatch, lift [reboarding waits](transport.md#timing) and credit [all paying buildings](economy.md#payments) and [eligible holders](economy.md#claims) once into the same player balance.
2. Check each member once on that common opening position for apparently meaningful legal actions using owner information only. Include capture, claim and boarding where available. Exclude Wait. See [transfers](economy.md#transfers) and [cancellation](production.md#cancellation) for player commands.
3. Automatically skip any actor without an apparent action. Brief yellow owner-only highlight, full AP saving. A skipped actor cannot act until next activation even if opportunities open. Others can still act on it legally. If all skip, close automatically with normal group-end checks.

Only the active controller issues gameplay commands. Actor orders require an eligible actor. No other player can issue orders or queue them for a future turn. The same restriction applies to AI. Finish an action and all pauses before switching. Simulation stays on this tick through actions, undo and real-time delays. Resolve remaining groups before advancing.
