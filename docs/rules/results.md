# Post-match results

[Index](../INDEX.md) · [R3](../rounds/03.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [R9](../rounds/09.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Victory tests](../playtesting/victory.md) · [Economy tests](../playtesting/economy.md) · Built by [Saves, replays and maps](../architecture/storage.md), [Simulation](../architecture/simulation.md), [Ending checks](../architecture/endings.md)

## Summary

Only after the entire match ends, show everyone the result, victory or draw reason, final tick and one row per player position. Mark AI takeover as **Replaced by AI** (**[H14](../reviews/round-9-audit.md#decisions)**), along with [late joiners](multiplayer.md#joining) and each AI's difficulty and [personality](ai.md#personalities) (**11.27**), and combine statistics across controllers. The result counts for a replaced player as if they had played on, including in any future rating. Report win, loss or draw, enemy units destroyed, units lost, buildings captured, resources earned and spent. No score or placement rankings. Allow full replay from each player's viewpoint or all-seeing view. Preserve fog through elimination during play apart from [delayed spectators and team views](multiplayer.md#spectators-and-eliminated-players), including [local playback](visibility.md#playback).

A side is one player in a duel or free-for-all, the whole team in team play. Teammates share results even if eliminated individually. Winning side wins and all others lose. Mark AI sides still fighting as undecided when a match [ends without human sides](multiplayer.md#saves) (**9.32**), and all remaining sides when an unresumed save expires (**[H16](../reviews/round-9-audit.md#decisions)**). In a draw include all sides entering the deciding check in contention, even simultaneous losses. Earlier eliminations lose even within the same group.

**9.39** Each player automatically keeps the last 20 replays (**provisional**) and can pin any permanently. Pinned replays do not count toward the 20. Include view switching, speed control and a timeline to jump along. See the [format](../architecture/storage.md#replays).

## Totals

| Statistic | Count once | Exclude |
| --- | --- | --- |
| Losses | Actual destruction including friendly fire, self-destruction and embarked deaths | Surviving units removed by elimination or surrender |
| Units destroyed | Enemy casualties credited to responsible player, passengers follow craft cause | Friendly kills and administrative removals |
| Earned | Actual HQ, building and tile income to recipient at payment, retained through elimination | Starting balance, transfers, refunds |
| Spent | Accepted costs less actual refunds, including prepaid outstanding or discarded orders | Transfers, removed unspent balances, setup credit and supply reservations |

Check each position before cash removal using starting balance + earned + received − sent − net spent = available cash. Count refunds from [unit orders](production.md#interruption) and [interrupted construction](buildings.md#construction) once each. Purchases count even when funded entirely by starting cash or a transfer. Continue the same ledger through [takeover](multiplayer.md#surrender).
