# Ships, submarines and sonar

[Index](../INDEX.md) · [R4](../rounds/04.md) · [R8](../rounds/08.md) · [Domains tests](../playtesting/domains.md)

## Navigation

Rivers and water under bridges follow ordinary navigation. One endpoint per water tile per layer. Pass through friendlies at normal cost within a layer. Enemies block passage there, including [hidden contact](movement.md#contact-and-fallback).

| Layer | Access | Orthogonal step |
| --- | --- | --- |
| Surface, including surfaced submarines | All surface vessels on any ordinary water, even narrow rivers, for initial playtesting | 1 point |
| Submerged | Submarines in all water including coastal, independent of ships above regardless of owner | Provisional 1.5 points |

Both states share the activation movement allowance. Dive or surface for 1 AP as a separate action into a vacant destination slot. Apply [sightings](movement.md#sightings) and blocked transition rules. No overwatch for the change alone. Later steps use normal detection and targeting in the new state. Remaining AP available.

Only designated weapons fire submerged (Round 8). Apply [normal attack reveals](combat.md#targeting) including the overwatch exception.

## Detection

Detect submerged submarines with active sonar or directly overhead on the same tile without a deck between, including from a ship under a bridge. No passive sonar or adjacency detection.

- Deliberate scan costs 2 AP, permanently spent even on an empty scan. An executed scan cannot be undone. Reveal contacts through the scanning group including switches. Restore normal visibility and markers at End or timeout.
- Use horizontal diamond distance centered on scanner. Land blocks the straight line, both land flanks required at an exact corner. No routing around land. Water under bridges remains open.
- Briefly reveal the scanner to each detected submarine's owner, then restore normal visibility and markers.
- **Provisional** radius 4. [Round 8](../rounds/08.md) compares providers side by side before adjusting ranges. [Revisit duration and scanning overall](../playtesting/domains.md) after testing.
