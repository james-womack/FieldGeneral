# Supply capacity

[Index](../INDEX.md) · [R4](../rounds/04.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R9](../rounds/09.md) · [R10](../rounds/10.md) · [R11](../rounds/11.md) · [Maps](maps.md) · [R13](../rounds/13.md) · [Economy tests](../playtesting/economy.md) · Built by [Simulation](../architecture/simulation.md), [Tests](../architecture/delivery.md)

## Budget

**Revision 6.26a** replaces 6.23's fixed cap with building-based growth. **Initial playtest** start at 24 supply per player, add qualifying building contributions up to 200 total. Weighted army capacity is separate from money and transport slots. No recurring cost or transfers. **7.6–7.7** Only Cities add capacity, provisionally +12 each before the ceiling. [Refineries and Oil Wells](economy.md#payments) provide income separately. See [unit weights](roster.md#prices-supply-and-build-time).

Owned intact supply buildings contribute even under [occupation](buildings.md#occupation), granting no income or activation while suspended. Recalculate from base and all qualifying bonuses on [construction](buildings.md#construction), ownership change or [removal](buildings.md#damage-and-removal). Neutral buildings contribute nothing. Capture transfers an intact bonus with ownership at commitment before results.

## Reservations

Available = max(0, capacity − living unit usage − all reservations).

- Count every living unit including embarked, hidden, stranded and skipped. Boarding and unloading do not change usage. Destruction or removal frees each weight once.
- Require full weight to fit on [purchase](production.md#orders) including waiting orders. Reserve immediately with payment. No reservation on preview or rejection.
- Surviving orders keep reservations through interruption or blockage. On deployment convert to living usage once with no extra charge. On removal without deployment release once independently of refunds. Reservation alone cannot guarantee recovery.

## Over capacity

If living usage plus reservations exceeds capacity, pause **all** [deployments](deployment.md), even if some fit individually. Keep living units and reservations. No order may exceed available supply. Operational work continues, finished orders hold the active slot and block the queue. Occupation still freezes work. Equality restores eligibility with normal retry timing.
