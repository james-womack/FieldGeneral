# Currency, income and transfers

[Index](../INDEX.md) · [R2](../rounds/02.md) · [R3](../rounds/03.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R9](../rounds/09.md) · [R10](../rounds/10.md) · [Maps](maps.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Economy tests](../playtesting/economy.md) · Built by [Simulation](../architecture/simulation.md), [Hidden information](../architecture/information.md), [Data files](../architecture/content.md)

## Payments

One spendable currency for economic purchases including [construction](buildings.md#construction). AP separate, [repairs](health.md#repairs) cost AP only. Each player has an individual balance. **7.6** The HQ provides baseline income. Each operational Refinery pays on its building activation. Each claimed Oil Well pays on its holder's activation. Other producers and [Cities](supply.md#budget) pay nothing. Gaining control alone pays nothing. Apply [occupation and capture](buildings.md) to buildings, including HQ suspension. [Former HQs](buildings.md#capture) never pay.

Each source pays automatically once at activation start, before checking for meaningful actions. Use updated funds. No input or AP. Keep payments through skip, undo, End and timeout without reversal or repetition. Normal [initiative](scheduling.md#tick-order), outside independent events. Within a [B9 group](scheduling.md#groups), even a lower-priority source pays before a higher-priority producer checks affordability. Payments in a later group cannot fund earlier purchases even that tick. Guaranteed future income can count for [recovery](victory.md#recovery).

Full payment even after Wait or automatic skip. Saved AP shortens cooldown and can accelerate income. Full first delay. Occupation freezes remaining building ticks without skips, discounts or payments. Use [7.3 building timing](scheduling.md#delay).

## Claims

Oil Wells are resource tiles on [open land or water](maps.md#placement) (**10.7**). All start unclaimed even under a starting unit. An empty tile has no controller. Ground units qualify on land and surface vessels including surfaced submarines on water. Require the correct surface, including under bridges. Submerged submarines, parked or airborne aircraft, embarked passengers and beached landers cannot hold sites.

1. Arrival alone grants nothing. Claim deliberately with ≥1 AP, spending all remaining AP without recovery savings. A legal claim counts for opening checks. Pending claim pays nothing and permits normal [undo](commitment.md) restoring AP. Commit at End or timeout before results only if still eligible and present. No new input at expiry.
2. Require the same continuously eligible holder. Departure, boarding, diving, beaching, destruction or removal ends pending or committed control immediately. Replacement, return or [fallback](movement.md#contact-and-fallback) after leaving requires a fresh claim even that group. A blocked first step preserves control. Only valid undo of departure or state change restores it.
3. The holder is the source, no separate tile schedule. First payment on its next activation after full delay if still holding. Use holder speed and recovery thereafter. Credit all eligible [group members](scheduling.md#groups) before any skip checks, even unselected or skipped. Later groups wait. No repeats on switches. Loss of control never claws back payments. After the last unit dies count no future tile income, check recovery at normal result time.

## Transfers

Surviving teammates may voluntarily send funds, never spend directly from each other's balances. Only between actions during the sender's own existing playable group before End or expiry, using its timer. Same for AI, which gives [on request or to save a teammate](ai.md#teamwork) (**11.29**). Transfers never create a handoff, prevent a skip or reopen a skipped group. No transfers during reactions or automatic resolution.

- One accepted transfer per other surviving teammate per group. Positive amount up to entire current available balance excluding spending and commitments. Recheck after each transaction. Switching and unrelated undo never reset allowances. Fresh playable group resets even on same tick. Previews and rejection use neither funds nor allowance.
- Atomically debit and credit full amount on acceptance, irreversible with [dependency locks](commitment.md#dependencies). No fee, AP, cooldown change, earnings or spending. Never repeat or reverse at End or timeout. Recipient can use funds at next legal opportunity. No interruption, extra activation or result check.
- Received money counts for individual survival. Promised gifts cannot guarantee recovery. Funds remain with recipient after sender elimination. Remove recipient's unspent balance on their elimination. Controller changes preserve balances and used allowances.

An accepted [cancellation](production.md#cancellation) can fund a gift before defeat while the sender still has [input](commitment.md#deadline) and allowance. A refund at capture commitment creates no transfer window. Test recovery on the balances left after all accepted transactions. [AI takeover](multiplayer.md#surrender) continues the same group with its remaining time and allowances.

## Privacy

Opponents see committed claims only while detecting the holder. Seeing terrain is insufficient. Clear live status on lost detection, leave only ordinary markers. Indistinguishable empty and secretly claimed sites look alike. Keep pending claims and reversible departures private. No new detection, targeting or refreshes.

Hide balances, amounts, transactions and notices from opponents and [spectators](multiplayer.md#spectators-and-eliminated-players) (**[H17](../reviews/round-9-audit.md#decisions)**) through elimination. Preserve ordinary board observations, event-time filtering in logs and local playback, and inference from visible actions, prices, claims and timing. Show [totals](results.md#totals) only after match end.

Survivors see surviving teammates' available balances during own input. Only participants receive transfer details. No itemized teammate purchases, orders or payment history. Settle immediately even while waiting. Show receipt privately on return to control, never in Waiting or handoff screens. Protect hidden timing.

## Provisional and deferred

- **Initial playtest** one configurable match-wide starting amount credited separately before first activations. Standard full payouts per eligible site, no override, site limit or diminishing returns. No recurring unit or building upkeep, debt, shortage penalties or extra comeback payments or bonuses. Use full guaranteed income for recovery.
- **8.14 provisional** Use the values below with [unit prices](roster.md#prices-supply-and-build-time).

| Setting | Value |
| --- | --- |
| Starting funds | 800 |
| HQ payment | 150 per activation |
| Refinery payment | 100 per activation |
| Oil Well payment | 50 per holder activation |
| [Building price step](buildings.md#prices) | 200 |

- **9.19** Hosts choose the starting amount from [presets or a custom value](multiplayer.md#match-settings).
