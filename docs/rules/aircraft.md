# Aircraft

[Index](../INDEX.md) · [R4](../rounds/04.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R9](../rounds/09.md) · [R11](../rounds/11.md) · [R13](../rounds/13.md) · [Domains tests](../playtesting/domains.md) · Built by [Data files](../architecture/content.md)

## Flight

One movement point per orthogonal step regardless of terrain or height below. See [airborne sight and fire](lines.md#range). **Deferred** fuel limits, none for initial testing.

One airborne endpoint per tile, independent of lower slots. Fly through friendly or enemy aircraft, including transit over a facility during takeoff and declared landing. Never stop airborne in an occupied slot. Use [fallback](movement.md#contact-and-fallback) on hidden occupancy, including the original ground or [Carrier](#carrier) slot if no legal airborne stop after launch.

Takeoff is part of the first move for 1 AP total. Check airborne [interception](overwatch.md#reaction) immediately above the facility before any horizontal step. Remaining AP may fund an attack. **[F6](../reviews/round-8-audit.md#decisions)** Aircraft parked at an Airfield or aboard a Carrier cannot attack or arm [overwatch](overwatch.md#stance) until they take off.

**7.33** A surviving parked aircraft may take off normally from a [destroyed Airfield](buildings.md#damage-and-removal), including interception and fallback to its original slot. The cleared site supports neither landing nor Airfield repairs.

## Landing

Only operational [Airfields](buildings.md#facilities) owned by the player or a [teammate](multiplayer.md#allied-access) (**9.5**) allow land-based landing and parking for [repair](health.md#repairs). The [Carrier](roster.md#naval) follows [8.2](#carrier) and the same allied access. Declare within a move, even on last AP, or order from directly overhead without a step with ≥1 AP. No late addition after ending airborne at 0 AP. **Revision** success spends all remaining AP and ends activation without recovery savings, replacing fixed 1 AP landing. See [blocked transitions](movement.md#contact-and-fallback).

Touchdown frees airspace and requires the single ground unit slot vacant. A parked aircraft counts as a ground target until takeoff. Ground weapons may engage, air-only weapons cannot. It does not [suspend operations](buildings.md#occupation). Check ground overwatch on touchdown in addition to airborne approach checks. A defender that fired has spent its shot. Apply [transition sightings](movement.md#sightings).

See [7.35 deployment](deployment.md#exits) for newly produced aircraft.

## Carrier

**8.2** The [Carrier](roster.md#naval) holds up to two aircraft in total, its owner's or [teammates'](multiplayer.md#allied-access) (**9.5**), excluding the Bomber and Strategic Bomber. It never produces aircraft.

- Use [declared landing](#landing) with a vacant Carrier slot in place of the ground slot. **[F1](../reviews/round-8-audit.md#findings)** Approach steps draw overwatch normally. Touchdown aboard adds no ground overwatch check, since aircraft aboard cannot be targeted.
- Aircraft aboard keep their own countdowns and turns, move with the ship and [take off](#flight) on their own first move. They are not frozen like [cargo](transport.md#timing).
- The Carrier [repairs](health.md#repairs) aircraft aboard on its own activation under the normal all-AP rule.
- Destroying the Carrier destroys every aircraft aboard and counts each as a [loss](results.md#totals). Airborne aircraft survive.
- Attacks and blasts affect only the ship. Aircraft aboard cannot be targeted or damaged separately.
- **[F7](../reviews/round-8-audit.md#decisions)** Aircraft aboard provide no sight. Opponents cannot inspect them, whether any are aboard, or their timeline entries. Launches and landings follow normal visibility. Apply the same [secrecy](transport.md#cargo) to losses when the ship sinks.
- **[F8](../reviews/round-8-audit.md#decisions)** A Transport Copter can land aboard only when empty.
- **[F9](../reviews/round-8-audit.md#decisions)** No takeoff or landing while the Carrier is under a [bridge deck](terrain.md#bridges). Aircraft aboard with no other action skip normally.

## Helicopters

**8.3** All [helicopters](roster.md#air) land and park only at Airfields and Carriers. Elsewhere they stay airborne. [Transport Copters](transport.md#copters) exchange passengers without landing.

## Stealth

**8.4** Every unit and building detects an airborne Stealth Fighter at half its normal sight range, rounded down, minimum 1. Apply [sight lines](lines.md#range) normally. [Overwatch](overwatch.md#stance) needs its own detection at this reduced range. A [Radar scan](lines.md#radar) reveals it at full scan range. A parked Stealth Fighter is seen normally. [Attack reveals](combat.md#targeting) are unchanged.

Its advantage is long-range air-to-air missiles. **Stat requirement** missile range exceeds the reduced detection range of every **air** unit except AWACS, so among aircraft only AWACS can spot it before it fires. AWACS needs base sight at least double that missile range. Ground units, ships and buildings are exempt and may detect it from beyond missile range, such as a possible future scout. It cannot attack ground units.
