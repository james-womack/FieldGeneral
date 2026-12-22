# Buildings, occupation and capture

[Index](../INDEX.md) · [R2](../rounds/02.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R9](../rounds/09.md) · [R10](../rounds/10.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Maps](maps.md) · [Victory tests](../playtesting/victory.md) · Built by [Simulation](../architecture/simulation.md), [Ending checks](../architecture/endings.md), [Data files](../architecture/content.md), [AI architecture](../architecture/ai.md), [Tests](../architecture/delivery.md), [Hidden information](../architecture/information.md)

## Facilities

**7.4, revision 10.3** The original HQ pays [baseline income](economy.md#payments) and trains Engineers only, replacing an HQ that could not produce. It works as a producer with normal [orders, slots and cancellation](production.md), price and [exits](deployment.md#exits), but builds at half speed (**provisional**), so an Engineer takes 20 ticks instead of 10. It pays and activates like any building, so ordering spends AP and moves its next payment from 8 ticks to 10 or 12. Its payment covers an Engineer, so an operational HQ almost always has an order or cancellation to offer and rarely skips (**[J2](../reviews/round-10-audit.md#findings)**). Its owner can set it to [Rest](scheduling.md#rest) (**12.17**). No upgrades or unit repairs. An operational HQ with an open exit counts for [zero-unit recovery](victory.md#recovery).

**7.5** Each facility has its own [orders and queue](production.md). The [roster](roster.md) assigns individual units within these roles.

| Producer | Units |
| --- | --- |
| HQ | Engineer only, at half speed |
| Barracks | Foot |
| Factory | Other ground |
| Airfield | Aircraft |
| Naval yard | Surface vessels and submarines |

**7.6** [Refinery](economy.md#payments) and [City](supply.md#budget) are distinct buildings. An [Oil Well](economy.md#claims) uses the existing claim rules and has no separate building activation. A City is distinct from [urban terrain](terrain.md#ground).

**7.14** No armed buildings, including HQs. No building attacks, reaction fire or automatic defensive shots. [P7](../playtesting/victory.md#building-defense) reopens weapons if capture proves too easy.

**7.15** [Repair](health.md#repairs) and [production](production.md#orders) share the same AP. A queue, including a blocked order, does not consume AP after purchase.

**7.17** Engineers can build [Radar](lines.md#radar). No defensive area bonuses or additional support auras in the initial roster. Apply [ordinary building sight](lines.md#range) to all operational sites.

## Construction

**7.8** Players can build on any suitable Plains or Road tile without designated plots. Only Forest and Swamp may be cleared for AP. Building and demolition use two turns. See [terrain](terrain.md#ground) and [map setup](maps.md#placement).

**7.9** Only the Engineer, a foot unit trained at a Barracks or [HQ](#facilities), can construct, clear or demolish. It can defend itself at half basic Infantry power. See its [weapons and stats](roster.md#weapons-and-health).

**7.10** Apply the [capture](#capture) sequence to each job on the Engineer's own tile. Require ≥1 AP and spend all remaining AP on each of two consecutive activations of the same Engineer. Use the same commitment, undo, interruption and missed follow-up rules. Count legal starts and finishes for [opening checks](scheduling.md#groups). No change to terrain or building functions until the second commitment.

Clearing converts Forest or Swamp to Plains at unchanged elevation. Recompute movement, cover and [sight lines](lines.md) at commitment. Building there takes two further activations. A newly completed building starts its full [first delay](scheduling.md#delay) at completion, without an immediate payment.

**7.11** Engineers can construct every producer except the HQ (**[J1](../reviews/round-10-audit.md#findings)**) and, for [initial playtesting P6](../playtesting/economy.md#construction), Cities and Refineries. HQs and Oil Wells are map-placed only. Apply [City supply](supply.md#budget) on completion before results.

**7.12** Clearing costs AP only. Require the full construction price at start. Reserve it on submission against other spending and gifts. Undo before first commitment restores it in full. At commitment charge once. If committed work lapses or the Engineer leaves or dies, abandon it and refund half once. Settle reversible departures on commitment. **D2** If the Engineer dies before first commitment, release the whole reservation. A refund from later destruction arrives immediately, before [recovery](victory.md#recovery) is checked. Elimination or surrender discards committed construction funds without refund, as with [orders](production.md#interruption). Completion costs nothing further. Count actual net [spending](results.md#totals) separately from [unit refunds](production.md#interruption). Use [building prices](#prices) and test with even amounts for exact halves.

**7.13** Apply identical placement limits at setup and in play. One building per Plains or Road tile, separate from Oil Wells. No beaches, urban sites, bridges or water. A naval yard requires orthogonally adjacent water. Check the underlying terrain even on a coast. The Engineer remains in the ground slot on completion.

**7.40** After the first committed action, show a generic work indicator only while an opponent detects the Engineer. Hide the job and planned type. No separately targetable structure until completion. An existing demolition target remains vulnerable. Respect [event-time visibility](visibility.md#playback) through undo, loss of detection and interruption. Opponents keep the [last seen state](visibility.md#observation) after unseen completion.

## Prices

**7.39 provisional** Express construction and upgrade prices in multiples of a single cash amount. **8.14** One step is 200, so prices are 200, 400 and 600 and half refunds stay whole. No additional currency.

| Multiple | Purchase |
| --- | --- |
| 1 | Barracks or Radar |
| 2 | Factory, Airfield, naval yard or any producer upgrade |
| 3 | City or Refinery |

## Upgrades

**7.20** Only producers other than HQs upgrade. Unlock advanced [orders](production.md#orders) at that facility only. No global research or changes to existing units, queued orders, AP or building timing. The [roster](roster.md) assigns individual units.

**7.21** One advanced tier per facility, retaining all basic options and unlocking every advanced order in its category. Require the operational basic producer itself, no other buildings, branches or external research.

**7.22** On its activation a basic producer can irreversibly pay the full upgrade price and 2 AP together. Count an affordable upgrade for opening checks even with full slots. Follow [purchase safeguards](production.md#orders) for preview, acceptance, undo and timeout, without any supply reservation. Upgrade immediately, continue the queue unchanged. First advanced purchase at a later activation. Include a feasible upgrade in [recovery](victory.md#recovery) only if all steps through delivery are possible.

**7.23** Retain the advanced tier through direct capture, neutralization and later reacquisition. Clear [orders](production.md#interruption) independently. No inherited production progress.

## Damage and removal

**7.27** Original and former HQs are always indestructible. All neutral buildings are protected while neutral, including after elimination. Owned non-HQs can be destroyed even under occupation. Resolve [targeting and blasts](combat.md#targeting) normally, with protected structures immune to all damage. Protection never extends to occupants. Area targeting stays independent of hidden targets.

**7.28** Use one Structure armor class. Provisionally start at 200 HP. See [damage types](combat.md#damage-types). Apply [typed damage](combat.md#damage) independently of co-located units. Plains and Roads give no cover.

**7.29** Engineers can [repair](health.md#repairs) damaged buildings. Capture and neutralization preserve current HP. No free healing or automatic regeneration.

**7.31** Demolish only an owned non-HQ via the [two-step Engineer job](#construction), no salvage. Keep the same target throughout. If it disappears first, end that job. At completion apply destruction once, including [full unit order refunds](production.md#interruption), without refunding the structure or its upgrade.

**7.32** On destruction at 0 HP or completed demolition, remove the building, its schedule, tier, sight and [supply](supply.md#budget) immediately. End occupation and any capture of that target. Leave the original terrain and surviving occupants including [parked aircraft](aircraft.md#flight), no ruins, clearance or salvage. Recheck [deployment](deployment.md#batch) and [results](victory.md#result-order) at normal boundaries. Rebuilding is fresh construction at full price with no inherited tier, orders, countdown or capture progress.

## Occupation

One ground unit can coexist with its own or a [teammate's](multiplayer.md#allied-access) building (**9.4**). Any ground unit able to reach an unguarded enemy building may occupy it regardless of capture ability. A defending ground unit blocks entry. HQs are indestructible. Eligible units there can still take damage. See [shared targets](combat.md#targeting).

At End or timeout after accepted actions finish, begin occupation only if an enemy ground unit remains. Crossing or a temporary stop neither suspends nor locks undo by itself. A parked aircraft or beached lander holds the ground slot but cannot suspend or capture. No new placement, landing or repair rights. A physical [exit blockage](deployment.md) is separate.

- Suspend operations without changing ownership. Owned intact [supply bonuses](supply.md) persist. Freeze exact activation ticks, no skips, savings or accumulated activations. Freeze [production](production.md#interruption) separately.
- Departure or destruction releases suspension. With unchanged ownership resume stored ticks. Departure alone permits normal undo, restoring occupation and exact ticks. No ticks pass during the group.
- If already due, preserve zero. If still released, same owner and eligible after the group or batch and result checks, insert once among remaining actors that tick by normal speed and seeded priority. No interruption, repeated activation or extra tick. A released producer can count toward recovery before acting.

## Capture

Only foot units capture eligible buildings including HQs. The same unit must use two separate consecutive activations. Each action requires ≥1 AP and spends all remaining AP, no recovery saving. A legal capture counts for skip checks.

Both actions stay private from opponents and pending until End or timeout. [Normal undo](commitment.md) removes the pending action and restores AP. At commitment apply progress, ownership, [order removal](production.md#interruption), [supply](supply.md) and resulting vision before checking victory. Warn the owner on committed start even under fog, identifying the building alone. No detection, targeting vision, identity, timeline or countdown disclosure.

- Nonlethal damage leaves progress intact. Destruction or departure including boarding immediately erases unfinished and pending progress. Returning or substituting a unit cannot restore it. Valid departure undo restores progress and suspension.
- After committed start, finish on that unit's very next activation or erase progress, including after undo of the second action followed by timeout. Staying still maintains occupation.
- [Neutralization](victory.md#elimination) preserves the same surviving capturer's uninterrupted progress and original deadline.

**7.24** On any capture, including from neutral, discard the old countdown even at zero. Start a [full first delay](scheduling.md#delay) at commitment. Apply continuous sight and City supply immediately. No same-tick activation or payment. Unchanged-owner release still uses [stored ticks](#occupation).

**7.25** Any ground unit may enter an unguarded neutral building under normal movement rules. The site stays inactive. Only foot units, including Engineers, can take it using the same two-step capture. Preserve uninterrupted progress on neutralization. No alert to a nonexistent owner. A ground occupant can block access without gaining control.

**7.26** After the original owner's elimination a former HQ remains indestructible and capturable. While owned and operational it provides [ordinary sight](lines.md#range) only. No payout, production, supply or [defeat condition](victory.md#elimination). Normal passive skip and occupation rules apply.
