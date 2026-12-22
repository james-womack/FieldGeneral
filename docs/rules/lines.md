# Sight and fire lines

[Index](../INDEX.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R9](../rounds/09.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Combat tests](../playtesting/combat.md) · [Domains tests](../playtesting/domains.md) · Built by [Simulation](../architecture/simulation.md), [Tests](../architecture/delivery.md)

## Range

Use horizontal Manhattan distance (diamond). Set weapon and [sight ranges](roster.md#sight) independently. Elevation alone changes neither damage nor direct or indirect range. Ground sight per target is max(1, base sight + observer elevation − target elevation), with no upper cap. Still check obstruction and concealment.

All airborne units stay at +5. If either endpoint is airborne, use base sight range without height adjustment. Apply normal line and corner checks to sloping lines with airborne endpoints. Airborne targets receive no ground cover. Intervening reductions still apply.

**7.18** Operational [buildings](buildings.md#facilities) provide continuous ordinary sight and spotting to their owner as ground observers with base sight 1. Apply elevation, obstruction and concealment normally. Lose it on [suspension](buildings.md#occupation), destruction or neutralization. No AP or activation needed. Spotting never substitutes for overwatch's own detection.

## Radar

**7.19** A constructed or starting [Radar](buildings.md#facilities) can spend 2 AP to scan a provisional 5-tile diamond centered on itself through terrain, concealment and bridge decks. Reveal surface and airborne targets to its owner, including ground occupants, buildings and surface vessels. No submerged or embarked contacts. This includes the [Stealth Fighter](aircraft.md#stealth). Permit the scan even with no contacts. Commit on execution like [sonar](naval.md#detection), no refund or undo.

Detection and spotting persist through switches until [group](scheduling.md#groups) End or timeout, then apply ordinary [fog and markers](visibility.md#observation). No new attack rights through solid obstacles or changes to reaction detection. An earlier opening skip stands even if a target is revealed. A solo scan may provide intelligence without an opportunity to fire.

## Obstruction

Trace a straight line between endpoints for sight and direct fire. Sample halfway between entry and exit within each intervening tile interior. Individual buildings block neither ground sight nor direct fire. Use underlying terrain. [Torpedoes](naval.md#navigation) are also blocked by any land between. Intervening ground units of either side do not block direct shots.

| Obstacle | Sight | Direct fire |
| --- | --- | --- |
| Ground above line | Blocked even from higher ground | Blocked even with spotting |
| Mountain with less than 2 levels clearance above its ground | Can see into it, blocked beyond | Can shoot into it, blocked through it |
| Forest with less than 1 level clearance | See through one, see the second tile but no farther | Each intervening interior halves remaining damage |

At or above each clearance threshold ignore that intervening obstacle. Target [cover](terrain.md#ground) applies once, separately. Indirect fire crosses ridges without trajectory clearance and ignores intervening forests, subject to legal targeting and range.

At exact corners use crossing height for both flanks. Cleared sides and trees touching only a corner add no obstruction or penalty. Two solid sides block sight and direct fire. One allows sight and reduces remaining direct damage by 10% per such corner, whether bank or rock. With both sides clear, apply no corner penalty. See [splash](combat.md#blasts) for separate checks.

## Detection

With [fog off](multiplayer.md#match-settings) (**9.16**) every enemy counts as spotted. Only overwatch uses the detection rules below. [Radar scans](#radar) are unavailable.

Seeing forest does not reveal ground occupants. Normal ground detection requires orthogonal adjacency. Airborne observers need distance 0 or 1. Range and obstruction still apply. Contact and overwatch can temporarily reveal. A currently detecting unit or [building](#range) of the same player or [team](multiplayer.md#teams) (**9.2**), including an active [Radar scan](#radar), can spot for ordinary direct fire beyond the shooter's forest sight limit, never through a solid obstruction. Standard [overwatch](overwatch.md) requires own detection.
