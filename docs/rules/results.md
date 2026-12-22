# Post-match results

[Index](../INDEX.md) · [R3](../rounds/03.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [R9](../rounds/09.md) · [Victory tests](../playtesting/victory.md) · [Economy tests](../playtesting/economy.md)

## Summary

Only after the entire match ends, show everyone the result, victory or draw reason, final tick and one row per player position. Mark AI takeover and combine statistics across controllers. Report win, loss or draw, enemy units destroyed, units lost, buildings captured, resources earned and spent. No score or placement rankings. Allow full replay from each player's viewpoint or all-seeing view. Preserve fog through elimination during play, including [local playback](visibility.md#playback).

A side is one player in a duel or free-for-all, the whole team in team play. Teammates share results even if eliminated individually. Winning side wins and all others lose. In a draw include all sides entering the deciding check in contention, even simultaneous losses. Earlier eliminations lose even within the same group.

## Totals

| Statistic | Count once | Exclude |
| --- | --- | --- |
| Losses | Actual destruction including friendly fire, self-destruction and embarked deaths | Surviving units removed by elimination or surrender |
| Units destroyed | Enemy casualties credited to responsible player, passengers follow craft cause | Friendly kills and administrative removals |
| Earned | Actual HQ, building and tile income to recipient at payment, retained through elimination | Starting balance, transfers, refunds |
| Spent | Accepted costs less actual refunds, including prepaid outstanding or discarded orders | Transfers, removed unspent balances, setup credit and supply reservations |

Check each position before cash removal using starting balance + earned + received − sent − net spent = available cash. Count refunds from [unit orders](production.md#interruption) and [interrupted construction](buildings.md#construction) once each. Purchases count even when funded entirely by starting cash or a transfer. Continue the same ledger through [takeover](multiplayer.md#surrender).
