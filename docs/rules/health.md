# Health and repairs

[Index](../INDEX.md) · [R4](../rounds/04.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R9](../rounds/09.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Combat tests](../playtesting/combat.md) · Built by [Data files](../architecture/content.md)

## Survival

**8.11 provisional** Maximum HP varies by [unit](roster.md#weapons-and-health), 60–160 with 100 as standard. In play show health as 0–100% of maximum, including [structures](buildings.md#damage-and-removal), damage and repair previews. A [Unit Directory](interface.md#match-screen) lists true HP values. Rules always use exact HP. Limit the display to 1–99% for any damaged survivor, so it never shows 0% or 100%. See [building HP and protection](buildings.md#damage-and-removal). Full effectiveness down to 1 HP. At 0 immediately destroy, stop actions, remove from schedule, release occupation and free space. Brief visible effect, no persistent wreck, obstruction or cover. Respect [fog](visibility.md#observation).

## Repairs

**Initial playtest** include repairs to surviving units, capped at maximum HP. Allow repeated repairs between recipient activations. Restore 20 HP for the first AP plus 10 per extra AP, so 40 HP for 3.

| Confirmed mechanic | Rule |
| --- | --- |
| Provider | Designated friendly building or dedicated support unit during its own activation. Mobile units cannot repair themselves |
| Cost | Require ≥1 AP, spend all remaining provider AP. No recovery saving, recipient AP or resource cost |
| Range | Same tile or orthogonally adjacent, elevation difference ≤1 |
| Scaling | Each additional AP adds less than the first |
| Eligibility | **7.15** Each operational [producer](buildings.md#facilities) except the HQ repairs its own unit category. **8.12** Mobile providers are the [Carrier](aircraft.md#carrier) for aircraft aboard, the Engineer for ground vehicles, and the Humvee and Armored Personnel Carrier for foot units. **9.6** Includes [teammates'](multiplayer.md#allied-access) units |

**7.16** Require a damaged surviving unit within normal repair limits. Ground units must be unembarked. Aircraft must be [parked at the repairing Airfield](aircraft.md#landing), or aboard the [Carrier](aircraft.md#carrier) repairing them (**[F1](../reviews/round-8-audit.md#findings)**). Vessels must be afloat on the surface, including surfaced submarines. No airborne, submerged, beached or embarked repairs at buildings.

**7.29–7.30** An Engineer may also repair a damaged, surviving [building](buildings.md#damage-and-removal) owned by its player or a [teammate](multiplayer.md#allied-access) (**9.6**) under the same range, rate, all-AP cost and repeat rules. Cap at maximum building HP. This repair affects no other unit, so it can be [undone](commitment.md#dependencies) until End or timeout, unlike repairs of units (**[M14](../reviews/round-12-audit.md#findings)**). Repair uses the Engineer's activation, so it cannot restart or advance suspended operations or break capture.

## Deferred effects

Omit suppression, separate immobilization and extra temporary stat modifiers initially. Revisit suppression after overwatch testing and the others after playtesting. Existing movement limits, cover, sonar and recovery stand. Electronic warfare is [deferred](roster.md#air) with its aircraft.
