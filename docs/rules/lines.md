# Sight and fire lines

[Index](../INDEX.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R8](../rounds/08.md) · [R12](../rounds/12.md) · [Combat tests](../playtesting/combat.md) · [Domains tests](../playtesting/domains.md)

## Range

Use horizontal Manhattan distance (diamond). Set weapon and sight ranges independently. Elevation alone changes neither damage nor direct or indirect range. Ground sight per target is max(1, base sight + observer elevation − target elevation), with no upper cap. Still check obstruction and concealment.

All airborne units stay at +5. If either endpoint is airborne, use base sight range without height adjustment. Apply normal line and corner checks to sloping lines with airborne endpoints. Airborne targets receive no ground cover. Intervening reductions still apply.

## Obstruction

Trace a straight line between endpoints for sight and direct fire. Sample halfway between entry and exit within each intervening tile interior. Individual buildings block neither ground sight nor direct fire. Use underlying terrain. Intervening ground units of either side do not block direct shots.

| Obstacle | Sight | Direct fire |
| --- | --- | --- |
| Ground above line | Blocked even from higher ground | Blocked even with spotting |
| Mountain with less than 2 levels clearance above its ground | Can see into it, blocked beyond | Can shoot into it, blocked through it |
| Forest with less than 1 level clearance | See through one, see the second tile but no farther | Each intervening interior halves remaining damage |

At or above each clearance threshold ignore that intervening obstacle. Target [cover](terrain.md#ground) applies once, separately. Indirect fire crosses ridges without trajectory clearance and ignores intervening forests, subject to legal targeting and range.

At exact corners use crossing height for both flanks. Cleared sides and trees touching only a corner add no obstruction or penalty. Two solid sides block sight and direct fire. One allows sight and reduces remaining direct damage by 10% per such corner, whether bank or rock. With both sides clear, apply no corner penalty. See [splash](combat.md#blasts) for separate checks.

## Detection

Seeing forest does not reveal ground occupants. Normal ground detection requires orthogonal adjacency. Airborne observers need distance 0 or 1. Range and obstruction still apply. Contact and overwatch can temporarily reveal. A currently detecting unit of the same player can spot for ordinary direct fire beyond the shooter's forest sight limit, never through a solid obstruction. Standard [overwatch](overwatch.md) requires own detection.
