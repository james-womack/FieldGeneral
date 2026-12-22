# Victory, recovery and elimination

[Index](../INDEX.md) · [R2](../rounds/02.md) · [R3](../rounds/03.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [R9](../rounds/09.md) · [R10](../rounds/10.md) · [Maps](maps.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Victory tests](../playtesting/victory.md) · Built by [Ending checks](../architecture/endings.md), [Simulation](../architecture/simulation.md), [AI architecture](../architecture/ai.md), [Tests](../architecture/delivery.md), [Hidden information](../architecture/information.md)

## Result order

Check once after each simultaneous [independent event batch](scheduling.md#tick-order) before groups. Separately check after every group commits, including automatic closure, timeout and final occupation changes. Destruction is immediate, victory never mid-group. At group end stop at the first decided result.

1. Normal victory and elimination, original HQ losses before production checks.
2. [All accepted surrenders](multiplayer.md#surrender) together and their result, including accepted [AI offers](ai.md#votes-and-surrender) (**11.34**).
3. **[H1](../reviews/round-9-audit.md#findings)** End [without human sides](multiplayer.md#saves) if every human's side is eliminated and two or more AI sides survive (**9.32**). Skip this in a match that [started with no human seat](ai.md#maps-and-test-play) (**11.39**).
4. Negotiated draw among current survivors.
5. Permanent stalemate in the resulting position.

While play continues announce only the eliminated player's identity at the check, even under fog. No cause, attacker, place, hidden timestamp, asset or casualty details in notices, logs or playback. Apply event-time visibility independently. No marker, frozen countdown or access changes, except the [team view](multiplayer.md#spectators-and-eliminated-players) (**9.13**) and the public board with fog off (**[H11](../reviews/round-9-audit.md#decisions)**). Allow timing inference. At match end use [shared results](results.md).

## Elimination

Defeat by capture of a player's **original** HQ or by having zero living units and no production capability. Occupation alone is not capture. A former enemy HQ neither protects nor adds a defeat point. Count all living units including hidden, embarked, stranded, unarmed and skipped units. Exclude buildings and undelivered orders.

| Mode | Normal result |
| --- | --- |
| Duel | Defeat the opponent. If both qualify, sole completed HQ capturer wins, otherwise draw |
| Free-for-all (3+) | Eliminate individually. Last survivor wins. With none, sole decisive original HQ capturer at this check wins, otherwise draw |
| Teams | Eliminate individually even if allies have units or production. Last team with survivors wins. With none, sole team with decisive original HQ capture at this check wins, otherwise draw |

For free-for-all and teams remove original HQ losers and release their occupations **before** testing remaining players for production. On elimination immediately remove all surviving units including embarked units and [teammates' units aboard](multiplayer.md#allied-access) (**9.8**). Cancel their schedules and stances and end their occupations. Resume released countdowns. Preserve fog and markers. Neutralize and deactivate still-owned buildings until capture, preserving [uninterrupted progress](buildings.md#capture). Keep completed ownership transfers. Remove unspent balances and [discard remaining orders](production.md#interruption) without redistribution or inheritance. See [surrender exceptions](multiplayer.md#surrender).

## Recovery

At each normal production check count a viable path to deploying at least one unit under current conditions. Evaluate options without executing them. Check legal activation opportunities, [facility and upgrade access](buildings.md#upgrades), producer AP, money, guaranteed income, [cancellation](production.md#cancellation), full refunds, released [supply](supply.md), queued work and [exits](deployment.md). Cooldown or temporary shortage alone cannot eliminate. Never count a canceled order for both refund and delivery.

- Include guaranteed events and money already received. No remaining holder income at zero units. Exclude promised gifts and any voluntary help, including a teammate moving aside or an enemy leaving an occupied sole producer or HQ.
- A funded order or retry alone is insufficient. Count a currently open legal exit even with future competition. Resolve actual contention at deployment and reassess after the batch.
- Ignore the optional tick limit when assessing capability. Observe it in actual play without early delivery. A viable delivery after the deadline may prevent elimination before a draw.

Count a waiting order as a delivery path only if it can become active and deploy. At zero units a cancellation path needs an actual playable building group. An operational producer can supply one through [cancellation alone](production.md#cancellation), even with both slots full or over capacity. Simulate the chosen removals, promotions and new purchases in order. Check **all** surviving reservations against the resulting cap, including frozen ones. Do not assume deployment frees supply.

## Draws

Optional simulation tick limit with [presets](multiplayer.md#match-settings) (**9.20**), off by default and independent of real-time timers. Include all normal checks through the limit tick. If unresolved, draw before passing it even on a jump. Repetition grants no draw or entitlement. [Negotiated draws](multiplayer.md#votes) require unanimity.

Permanent stalemate applies with or without a limit. Preserve fog. Neither waiting, repetition nor elapsed time establishes it. Either test suffices after earlier checks.

- All actors must skip automatically and no future event can enable meaningful action. Income enabling production or viable deployment enabling action defeats this test. Futile retries alone do not.
- **Revision [B2](../reviews/round-6-audit.md#1-zero-unit-recovery)** extends A2 beyond permanent separation. Draw if no legal sequence can ever give any side a normal gameplay win, even with adjacent forces or repeated economic input. Consider all survivors, hidden assets, objectives, attacks across gaps, transport, cooperation, transfers, cancellations, production, construction, clearing, demolition, upgrades and future events. Ignore the optional time limit and negotiated endings for this proof. Apply individual recovery first, without voluntary help. A viable win that survivors decline still counts. If uncertain, continue. See the [proof](../architecture/endings.md#stalemate-proof).
