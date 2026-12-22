# Overwatch and interception

[Index](../INDEX.md) · [R1](../rounds/01.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R8](../rounds/08.md) · [R9](../rounds/09.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Initiative tests](../playtesting/initiative.md) · Built by [Simulation](../architecture/simulation.md), [Hidden information](../architecture/information.md)

## Stance

Only designated units may deliberately arm on their own activation. [Parked aircraft](aircraft.md#flight) cannot. Require ≥1 AP and spend all remaining AP, with no recovery saving. Until End or timeout the pending stance is private from opponents and undo restores exactly the committed AP subject to [dependencies](commitment.md#dependencies).

On commitment show a small icon on visible armed enemies. Show coverage only on inspection, using observer information alone. Hidden blockers cannot alter it. Clear both when stance or visibility ends.

Standard coverage spans all directions in normal weapon range with usual visibility and targeting. No chosen facing or zone. The defender must detect the target itself. Extra AP gives no benefit initially (**8.12**). There are no indirect spotting exceptions.

**8.12** Eligible units:

| Unit | Range |
| --- | --- |
| Machine Gunner, Rocket Man, Sniper, Tank, Battle Tank, Anti-Air Machine Gunner, Destroyer, Battle Cruiser | Normal |
| SAM | 3, reduced from 5 |
| Fighter | 2, reduced from 3 |
| Stealth Fighter | 3, reduced from 4 |
| Cruiser, air-defense missiles only (**[F12](../reviews/round-8-audit.md#decisions)**) | 3, reduced from 4 |

**8.13** A unit with two weapons uses the legal one dealing the most damage. Infantry, Engineer and all transports cannot use overwatch. **Revisit after playtesting** indirect units, including Mortar, if they prove too weak.

## Reaction

Check each entered step, even starting within coverage. Standard overwatch triggers only on movement and the listed transitions. Fire automatically on the first visible, in-range, legal enemy movement during an opponent's turn. No control change, defender input or tick advance. [Air interception](aircraft.md) is stationary standard overwatch.

| Also check | No extra check |
| --- | --- |
| Takeoff, touchdown except [aboard a Carrier](aircraft.md#carrier), successful [unloading](transport.md#transfers) | Standing still, attacking in place, boarding, diving, surfacing, failed transitions or merely becoming visible |

One shot per stance regardless of outcome. Firing ends it immediately. Otherwise expire at the defender's next activation start or on boarding. Renewal costs AP again.

Resolve qualifying defenders sequentially by descending speed, then [seeded priority](scheduling.md#tick-order) at the current tick. Recheck before each shot. After a kill later defenders retain unused shots and concealment.

Reveal each shooter to the mover, animate attacks and show results and damage in order. Pause movement and timer for up to 7–10 seconds according to first animation, including it, plus 2 seconds per additional shot actually fired on that step, scaled by [AI speed](ai.md#pace) during an AI's turn (**[L5](../reviews/round-11-audit.md#findings)**). **Revision 12.33** makes this the longest pause, replacing a fixed length. The moving player can [continue early](presentation.md#motion) once each shot's result has shown. Replace the normal [sighting pause](movement.md#sightings). Restore normal visibility and markers afterward. Firing locks the move. Survivors automatically continue clear routes for no extra AP.
