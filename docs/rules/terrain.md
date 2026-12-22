# Terrain, elevation and bridges

[Index](../INDEX.md) · [R4](../rounds/04.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R10](../rounds/10.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Maps](maps.md) · [Movement tests](../playtesting/movement.md) · Built by [Simulation](../architecture/simulation.md), [Data files](../architecture/content.md), [Tests](../architecture/delivery.md)

## Ground

Exactly one land type per tile. Painting replaces all previous terrain properties and preserves elevation. Changing elevation preserves terrain. Hills and mountains describe surface, independent of height. Urban streets are part of the block, buildings separate objects. See [R7 construction and clearing](buildings.md#construction). Desert is soft sand.

Use three ground movement classes. Mountain access is foot only. Swamp costs more than forest for every class. Beach follows desert properties and alone permits [lander arrivals](transport.md#shoreline), including offshore transfers.

**Initial playtest** uses nine land types. Equal-height movement costs are provisional. Cover is confirmed except where marked.

| Terrain | Foot | Wheeled | Tracked | Occupant reduction, direct / indirect |
| --- | ---: | ---: | ---: | --- |
| Plains | 1 | 1.5 | 1 | 0 / 0 |
| Road | 1 | 0.5 | 0.75 | 0 / 0 |
| Forest | 1.5 | 3 | 2 | 25% / 25% |
| Swamp | 2 | 4 | 3 | 10% / 0 |
| Desert or beach | 1.5 | 2 | 1 | 0 / 0 |
| Hill | 1.5 | 2 | 1.5 | 25% / 0 |
| Mountain | 3 | — | — | 50% / 25% |
| Urban | 1 | 1 | 1 | Provisional 50% / 50% foot, 25% / 25% wheeled, tracked and permitted parked aircraft |

At equal height, all except forest and mountain are open for sight and fire, with no intervening reduction or concealment. Foot, wheeled and tracked units can enter these tiles and forest. Apply [line checks](lines.md) separately. Urban cover grants no landing permission or movement class. Parked aircraft cannot currently use it, since [Airfields](buildings.md#construction) are never urban.

Rivers use ordinary water, navigation and bridges with no special currents or crossings. **Provisional** one water type, no depth classes. **Revisit after testing** water depths and additional terrain. Snow, ice, rubble and ruins remain candidates only.

## Elevation

Editor levels are integers −3 through +3, baseline 0. Check every adjacent pair alongside terrain permissions. Foot can climb or descend up to two levels per step, wheeled and tracked one. Pay destination terrain cost plus 1 per level climbed. Descents cost terrain only, never refund a climb.

## Bridges

**Initial playtest** permanent ground crossings. Revisit demolition after testing. Preserve the surface visibility decision from [A14](../reviews/completed-audits.md).

- **10.11** Straight, any length and width, following [map placement](maps.md#placement). Both ends must be [usable on foot](maps.md#validation).
- Flat deck at higher bank height. Apply normal step limits and uphill costs at both ends. Road costs, clear sight and direct fire along a level span, no deck cover.
- Every bridge permits vessels underneath. Deck and water have independent stopping slots even for enemies. Water remains available for sonar.
- Treat surfaces separately for visibility and area targeting even at equal numeric heights. Require sight of the chosen impact surface. The deck blocks sight and direct fire through it both ways, including overhead and spotted shots. It also blocks [Carrier takeoff and landing](aircraft.md#carrier). A view along the channel may reveal water without identifying occupants.
- Trace blasts from the chosen surface. Halve damage crossing the deck either way without changing eligible domains.
