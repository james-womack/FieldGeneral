# Landers and passengers

[Index](../INDEX.md) · [R2](../rounds/02.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R8](../rounds/08.md) · [R9](../rounds/09.md) · [R10](../rounds/10.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Maps](maps.md) · [Domains tests](../playtesting/domains.md) · Built by [Hidden information](../architecture/information.md), [Data files](../architecture/content.md)

## Shoreline

Only beaches permit landing. **Revision** offshore unloading onto beach is also allowed, superseding beach-first-only. Beaching uses the vacant single ground slot and prevents another ground stop there. No building suspension. Targetable as ground or surface vessel. A blast eligible for either or both hits once.

Orthogonal steps within ordinary movement, no extra AP. Craft height difference ≤1 per step. Add 1 point uphill to the following costs.

| Crossing | Base movement |
| --- | ---: |
| Water ↔ beach | 1 |
| Beach ↔ beach | 2 |

Every beach entered must have orthogonally adjacent water within one level. Ignore occupants for this terrain check. **Revision** permit lateral beach travel and immediate exit from any beach to any legal adjacent water, including a disconnected body, with or without shifting. Supersedes both earlier exit restrictions. Apply normal [surface passage](naval.md#navigation), stopping and contact.

## Transfers

- Board or unload between a lander in water and an orthogonally adjacent beach, or between a beached lander and orthogonally adjacent land. Apply passenger elevation step limits either way regardless of initiator (**provisional** for offshore). Unload only into a vacant legal ground slot respecting passenger terrain restrictions.
- Either participant may initiate boarding on its own activation, except that only the passenger may board a [teammate's](multiplayer.md#allied-access) craft (**9.7**). Only the lander initiates unloading. Initiator pays 1 AP per passenger. Other participant needs no simultaneous activation and gains no extra turn. Remaining lander AP usable normally.
- On landers each eligible passenger uses one slot regardless of type. **Provisional** two slots. **8.1, 8.4** The [Lander](roster.md#naval) carries foot units only. The Heavy Lander carries any mix of foot units and ground vehicles. See [transport AP](activation.md#provisional-roster).
- Success is irreversible for both. Lock [prerequisites](commitment.md#dependencies), including approach, frozen recovery inputs and canceled stances. Boarding cancels pending or armed passenger overwatch without refund or restoration. A pending stance may be undone before boarding.
- Boarding adds no overwatch check. Approaches and lander movement still trigger normally. Check [sightings](movement.md#sightings) and eligible overwatch against a successfully unloaded passenger. Spent reactions stay spent. Remove casualties immediately.
- Hidden occupants cannot affect preview or eligibility. Blocked unload costs 1 lander AP, locks attempt and prerequisites, keeps passenger aboard and countdown frozen. Apply the normal [contact](movement.md#contact-and-fallback) reveal and timer pause of up to five seconds, then normal visibility and markers. No passenger entry or reaction.

## Timing

Freeze passenger countdown aboard. No activation, skip or extra savings. Apply recovery once including at timeout. No AP carries over.

| Passenger when boarding | Delay stored |
| --- | --- |
| Not started, including later group on same tick | Remaining ticks, possibly zero |
| Active, including unselected group member | End activation. Use own AP remaining after boarding for adjusted delay |
| Already finished or skipped | Freeze resulting delay without recalculating. Skipped passenger cannot initiate |

On unloading resume with minimum one tick. Neither initiator can board that passenger onto any craft until its next activation **starts**. Lift before [group skip checks](scheduling.md#groups). A legal passenger pickup counts as an action. A genuine skip satisfies the wait, allowing a later lander pickup.

## Cargo

No passenger vision. Reevaluate sight immediately using lander and independent observers. Passengers aboard cannot be directly targeted or damaged by direct fire or blasts. Destroy all aboard with the craft afloat or ashore and discard frozen turns. No effect on those already unloaded.

Opponents cannot inspect contents, emptiness or delays. Show only independently visible transfer changes at event time including replay. Neither participant reveals a hidden counterpart. Preserve ordinary markers and casualty secrecy. Inference from visible transfers and [initiative](visibility.md#forecast) is allowed.

## Copters

**8.3** An airborne Transport Copter boards and unloads ground units on orthogonally adjacent ground tiles without landing. Apply [transfer](#transfers), [timing](#timing) and [cargo](#cargo) rules as for landers, without the beach requirement.

| Craft | Capacity |
| --- | --- |
| Transport Copter | One foot unit |
| Heavy Transport Copter | Two foot units or one ground vehicle, never both |

**8.4** Ground height never limits copter transfers. Require only a vacant slot and terrain legal for the passenger.

## Ground transports

**8.13** The [Humvee](roster.md#ground) carries one foot unit and the Armored Personnel Carrier two. Board and unload on orthogonally adjacent land without a beach. Apply [transfer](#transfers), [timing](#timing) and [cargo](#cargo) rules as for landers, including passenger step limits. Destruction kills passengers.

Both [heal adjacent foot units](health.md#repairs), never passengers aboard. They can ride a Heavy Lander or Heavy Transport Copter only when empty. No craft, including a [Carrier](aircraft.md#carrier), may carry another loaded craft.
