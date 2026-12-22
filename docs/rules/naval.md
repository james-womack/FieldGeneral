# Ships, submarines and sonar

[Index](../INDEX.md) · [R4](../rounds/04.md) · [R8](../rounds/08.md) · [R9](../rounds/09.md) · [R10](../rounds/10.md) · [R11](../rounds/11.md) · [R13](../rounds/13.md) · [Maps](maps.md) · [Domains tests](../playtesting/domains.md) · Built by [Data files](../architecture/content.md)

## Navigation

Rivers and water under bridges follow ordinary navigation. Connected water shares [one height](maps.md#placement) (**10.10**). One endpoint per water tile per layer. Pass through own and [teammates'](multiplayer.md#allied-access) vessels at normal cost within a layer. Enemies block passage there, including [hidden contact](movement.md#contact-and-fallback).

| Layer | Access | Orthogonal step |
| --- | --- | --- |
| Surface, including surfaced submarines | All surface vessels on any ordinary water, even narrow rivers, for initial playtesting | 1 point |
| Submerged | Submarines in all water including coastal, independent of ships above regardless of owner | **8.7 provisional** 2 points |

Both states share the activation movement allowance. **Revision 8.6** Dive for 2 AP or surface for 1 AP as a separate action into a vacant destination slot, replacing 1 AP for both. Apply [sightings](movement.md#sightings) and blocked transition rules. No overwatch for the change alone. Later steps use normal detection and targeting in the new state. Remaining AP available.

**8.5** Both submarines can fire torpedoes at ships and submarines while submerged and stay submerged. **[F10](../reviews/round-8-audit.md#decisions)** Any land tile between shooter and target blocks a torpedo at every height, with both land flanks required at an exact corner as for [sonar](#detection). Water under bridges stays open. A [beached lander](transport.md#shoreline) can still be hit when only water lies between. Other [direct fire checks](lines.md#obstruction) apply.

The Missile Submarine fires land-attack missiles in either state:

| State | Missile AP | Range |
| --- | --- | --- |
| Surfaced | 2 | Longer |
| Submerged | All remaining, minimum 3 | Slightly shorter |

**8.6** Both submarines have 3 AP, offset by slower submerged movement. Every launch still [ends the activation](activation.md#actions). Movement after a surfaced launch was declined. Apply [normal attack reveals](combat.md#targeting) including the overwatch exception.

## Detection

With [fog off](multiplayer.md#match-settings) (**9.16**) submerged submarines are always spotted, except for overwatch, and scans are unavailable.

Detect submerged submarines with active sonar or directly overhead on the same tile without a deck between, including from a ship under a bridge. No passive sonar or adjacency detection.

- **8.5** Only the Destroyer, Submarine and Missile Submarine have sonar.
- Deliberate scan costs 2 AP, permanently spent even on an empty scan. An executed scan cannot be undone. Reveal contacts through the scanning group including switches. Restore normal visibility and markers at End or timeout.
- Use horizontal diamond distance centered on scanner. Land blocks the straight line, both land flanks required at an exact corner. No routing around land. Water under bridges remains open.
- Briefly reveal the scanner to each detected submarine's owner, then restore normal visibility and markers.
- **Provisional** radius 4. [Revisit duration and scanning overall](../playtesting/domains.md) after testing.

**8.9** A submerged submarine sees ships, land, ground units and buildings (**[F11](../reviews/round-8-audit.md#decisions)**) at half its [normal sight](roster.md#sight), rounded down, minimum 1, before height is applied. That gives the Submarine 1 tile and the Missile Submarine 2. [Concealment and obstruction](lines.md#detection) apply normally. It does not see airborne units. Finding other submerged submarines follows the sonar and overhead rules above.
