# Production orders

[Index](../INDEX.md) · [R1](../rounds/01.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R11](../rounds/11.md) · [R13](../rounds/13.md) · [Economy tests](../playtesting/economy.md) · Built by [Simulation](../architecture/simulation.md), [Ending checks](../architecture/endings.md)

## Orders

Only an operational producer on its own activation can accept orders. Require the matching [facility and local tier](buildings.md#upgrades). Count an apparently legal purchase in its meaningful-action check after [income](economy.md#payments). Later funds cannot reopen a skip.

Require and deduct exactly 1 producer AP, full price and [supply reservation](supply.md#reservations) together per accepted order, including waiting orders. No later payment. Committed funds cannot be spent or transferred. Opening checks reserve nothing. If two producers can each afford the same last funds or supply, recheck at acceptance in the chosen action order. Further actor actions require remaining AP and legality.

Preview and set an optional [exit preference](deployment.md#exits) freely. Rejections and previews consume nothing. Acceptance is irreversible even in this group. Normal [dependency locks and timeout](commitment.md) preserve accepted orders and unrelated undo. Changing plans requires cancellation.

**Provisional** one active and one prepaid waiting order per producer. Waiting earns no progress.

Apply [fog](visibility.md#forecast) to skip checks, order and cancellation controls, previews and explanations. A concealed exit occupant or competitor cannot change them. Resolve actual occupancy at [deployment](deployment.md#batch) and in [recovery](victory.md#recovery). A finished order remaining in its slot can permit inference. Never identify a hidden cause, forecast a secret retry or grant contact vision.

## Queue

Measure active work in elapsed operational simulation ticks from entering the active slot. No real-time progress during a group. AP savings, activation frequency and skips have no effect. See [build times](roster.md#prices-supply-and-build-time). [HQs](buildings.md#facilities) take twice as long (**10.3**). Completion is an [independent event](deployment.md#batch).

Finished but blocked orders stay active and cancelable. No bypass. On deployment or removal immediately promote a surviving waiting order with its payment and reservation, no extra AP, activation or waiting credit. A suspended producer stays suspended. For [contention](deployment.md#contention) use the actual finish tick after all work pauses, never an earlier estimate. No promotion on simultaneous removal. Canceling only the waiting order leaves the active one untouched.

## Cancellation

Cancel any own undelivered order including a waiting, suspended or finished order in any own playable group. An available cancellation prevents automatic skip at **every operational producer**, even for another site's order. It cannot alone prevent other actors skipping, reopen a skip or grant outside input. Occupied producers stay suspended.

Free reversible preview shows order, progress lost, supply released and full original refund. Acceptance immediately and irreversibly removes order and progress, releases supply and refunds full price once at every stage. Available again that group for legal actions. Costs 0 AP, no cooldown effect or AP restoration. Use normal dependencies. At expiry finish accepted cancellation once, discard previews. No mid-group victory check even on last order. See [recovery](victory.md#recovery).

## Interruption

| Event | Effects on all undelivered orders, including finished |
| --- | --- |
| Committed occupation | Freeze both slots. Preserve work remaining, actual completion tick if finished, queue order, funds and reservations. No work, deployment or automatic refund. Cancellation elsewhere remains legal |
| Release under unchanged ownership | Resume exact work independently of building countdown. Reversible departure undo restores suspension without elapsed time. Apply [retry timing](deployment.md#batch) even if activation resumes at zero |
| Completed capture | At commitment clear both slots together and fully refund original prices to former owner before results. Empty producer, no private order details for capturer. Undone capture leaves suspension intact |
| Producer destruction or [demolition](buildings.md#damage-and-removal) | Immediately clear both slots and fully refund owner once. No refund for deployed units even if killed by same attack. HQs indestructible |
| Elimination or surrender | Discard remaining orders and committed funds without refund or redistribution. No inherited production at neutral sites. Preserve uninterrupted partial capture. [AI takeover](ai.md#takeover) instead preserves position |

Settle each accepted order once. A retry or completion belongs to that order, never to its slot. Ignore stale attempts even if the same unit type is reordered. Promotion retains the waiting order's identity. A deployed unit's later loss releases living usage only.

Clearing discards work and attempts, releases reservations once without promotion or delivery. Previous refunds stand and may enable recovery elsewhere. Original HQ loss still takes priority. Remove unspent funds at elimination without double counting or intervening spending or transfer window.
