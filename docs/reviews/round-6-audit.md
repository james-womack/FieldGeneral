# Round 6 consistency audit

[Resume](../INDEX.md) · [R6 decisions and revisions](../rounds/06.md) · [R4–5 resolutions](completed-audits.md) · [Economy checks](../playtesting/economy.md)

**Complete.** B2 and B9 approved. Other findings apply existing rules. No open decisions. Written scenarios against [R1](../rounds/01.md), [R2](../rounds/02.md), [R3](../rounds/03.md), [R4](../rounds/04.md) and [R5](../rounds/05.md). No playtest results.

## 1. Zero-unit recovery

- **Major B1** — [Recovery](../rules/victory.md#recovery) requires one feasible sequence. A frozen order worth 100 at full reservation can fund a 100 replacement with a usable exit via cancellation at another operational producer. A price of 101 needs another guaranteed 1 if no other funds remain. A frozen slot alone grants no input. Exclude voluntary help, count guaranteed releases. A waiting order needs a way past the active slot.
- **Critical B2 revision** — [Extend A2](../rules/victory.md#draws) to proven impossibility of any gameplay win. Futile purchase and cancellation turns can defeat all-skip even without physical separation. Keep playing if a possible win is declined or proof is uncertain.

## 2. Same-tick order

- **Major B3** — [A7 and deployment](../rules/deployment.md#batch) give different outcomes for independent and group changes. A cap drop below commitments in the batch blocks placement. Later group loss cannot recall a deployment. Original HQ removal can save a third player's production before the check, even on the final tick. Release at zero can restore an activation that tick without a second deployment pass.
- **Minor B4** — [Single exit](../rules/deployment.md#contention) shared by two unitless players counts for both until placement. Oldest completion, then seeded priority, regardless of listing order. Recheck the loser for alternatives immediately. Use actual completion after freezes, never the forecast. Multiple exits await [R7](../rounds/07.md).
- **Major B9** — [Group units and buildings together](../rules/scheduling.md#groups). Pool all opening payments before skips, allow switching, share transfer limits and count each member once for the [timer](../rules/commitment.md#deadline). A visible opponent can split payments. An intervening hidden one cannot.

## 3. Both order slots

- **Major B5** — [Settlement](../rules/production.md#interruption) follows the individual order. Cancel active, promote waiting, destroy producer → two refunds total. Destroy both together → no promotion. Capture then original HQ defeat removes refunded cash, direct neutralization discards outstanding costs. Old retries never deliver a replacement.
- **Minor B6** — [A4–A6 and the deadline](../rules/commitment.md#deadline) separate zero AP from zero seconds. Player commands can follow the last resolved action in an open group. Unrelated undo cannot restore purchase AP or reverse settlement. No opportunity between commitment and defeat.
- **Major B10** — [Order controls](../rules/production.md#orders) cannot probe an unseen exit. Use owner information for options, the actual board for recovery and delivery. Failure to deploy and identity-only elimination can permit inference under A9–A10.

## 4. Team transfers

- **Major B7** — [Gifts before defeat](../rules/economy.md#transfers) can drain the sender's only recovery funds. Check actual balances before resolving surrender votes. A replacement AI cannot resend to the same recipient this group. No [receipt](../rules/economy.md#privacy) in Waiting, before local control returns or via another player's playback.
- **Minor B8** — [Net totals](../rules/results.md#totals), illustrative only. Start 100, earn 20, prepay 70 + 40, cancel 70 and send 80. Cash 0, earned 20, spent 40 if the remainder is discarded. Destruction refund instead leaves 40 cash before removal and 0 spent. Recipient earns 0 from the gift.
- **Playtest P5** — One outstanding order can force repeated [cancellation prompts](../rules/production.md#cancellation) across all operational producers. Each playable team group with a surviving teammate also permits gifts from available cash. Buying again consumes AP and refunds never restore it, so there is no unlimited purchase cycle within one activation. Track [extra turns and delays](../playtesting/economy.md#supply).

## 5. Balance

- **Playtest P3** — [Income](../playtesting/economy.md#income-and-claims) per tick favors cheap fast holders and idle sources when savings survive rounding. Watch early gains compound with [6.26a supply growth](../rules/supply.md#budget), especially near the ceiling.
- **Playtest P4** — [Queues and recovery](../playtesting/economy.md#orders-and-deployment) can protect a player who cannot act in time. Measure retries plus [6.42 first delay](../rules/scheduling.md#delay) against the second HQ capture. Compare separate and pooled [openings](../playtesting/economy.md#deferred-balance) and recovery after losing the last holder.

Keep [R7](../rounds/07.md) building functions, budgets, cooldowns, bonuses and exit rules open. [R8](../rounds/08.md) sets weights, prices, durations, starting funds and all payouts. No provisional values changed.
