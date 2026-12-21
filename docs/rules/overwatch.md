# Overwatch and interception

[Index](../INDEX.md) · [R1](../rounds/01.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R8](../rounds/08.md) · [R12](../rounds/12.md) · [Initiative tests](../playtesting/initiative.md)

## Stance

Only designated units may deliberately arm on their own activation. Require ≥1 AP and spend all remaining AP, with no recovery saving. Until End or timeout the pending stance is private and undo restores exactly the committed AP subject to [dependencies](commitment.md#dependencies).

On commitment show a small icon on visible armed enemies. Show coverage only on inspection, using observer information alone. Hidden blockers cannot alter it. Clear both when stance or visibility ends.

Standard coverage spans all directions in normal weapon range with usual visibility and targeting. No chosen facing or zone. The defender must detect the target itself. [Round 8](../rounds/08.md) decides eligibility, indirect spotting exceptions and any benefit for extra AP. None assigned yet.

## Reaction

Check each entered step, even starting within coverage. Standard overwatch triggers only on movement and the listed transitions. Fire automatically on the first visible, in-range, legal enemy movement during an opponent's turn. No control change, defender input or tick advance. [Air interception](aircraft.md) is stationary standard overwatch.

| Also check | No extra check |
| --- | --- |
| Takeoff, touchdown, successful [unloading](transport.md#transfers) | Standing still, attacking in place, boarding, diving, surfacing, failed transitions or merely becoming visible |

One shot per stance regardless of outcome. Firing ends it immediately. Otherwise expire at the defender's next activation start or on boarding. Renewal costs AP again.

Resolve qualifying defenders sequentially by descending speed, then [seeded priority](scheduling.md#tick-order) at the current tick. Recheck before each shot. After a kill later defenders retain unused shots and concealment.

Reveal each shooter to the mover, animate attacks and show results and damage in order. Pause movement and timer for 7–10 seconds according to first animation, including it, plus 2 seconds per additional shot actually fired on that step. Replace the normal [sighting pause](movement.md#sightings). Restore normal visibility and markers afterward. Firing locks the move. Survivors automatically continue clear routes for no extra AP.
