# Recovery and stalemate checks

[Index](../INDEX.md) · [R13](../rounds/13.md) · [Victory, recovery and draws](../rules/victory.md) · [Results](../rules/results.md) · [Buildings](../rules/buildings.md)

Both run on the host with the true state during the [result check](../rules/victory.md#result-order). They announce only the allowed result. All items are **Default**.

## Recovery check

**13.38** Runs only for a player with no living units. It must be exact, since a mistake would eliminate someone wrongly or keep a beaten player in.

[Cancellation](../rules/production.md#cancellation) is free, refunds everything and releases supply. Canceling every order except the one being tested can therefore only help, so there is no need to try combinations. The player survives if any test passes:

1. **An existing order** After canceling all others, it is or becomes active, finishes, fits the supply limit and has an open legal [exit](../rules/deployment.md#exits).
2. **A new order** After canceling everything, an operational producer can offer a unit at its tier, or after an affordable upgrade. The money at hand plus [guaranteed income](../rules/victory.md#recovery) covers it, its supply fits and an exit is open.

- Producers and payers need a possible activation. Guaranteed releases count. Gifts and other players' voluntary moves do not.
- An operational HQ or Refinery pays without end, so its price can always be met. Otherwise only money at hand and refunds count.
- Cancel only through a building group that will be playable. If no producer can act, no cancellation is assumed.
- Tests compare this with a slow search through every possible order on small positions.

## Stalemate proof

**13.39** ([B2](../rules/victory.md#draws)) Declare a draw only when a win is **proved** impossible. No proof means play on. Missing a real stalemate is allowed. Ending a live match is not.

**Method** Work out more than any side could really do. If even that gives nobody a win, no real sequence can. For each side assume:

- all time, money and activations it could ever use, and full cooperation from every other player
- no fog, enemy blocking, overwatch or losses
- every unit it owns or could ever produce, with any building, clearing, upgrade, capture and transport it could ever reach

Repeat until nothing new can be reached. Count a resting actor as able to act. Then stop and **play on** if any of these is possible:

1. A foot unit of any side can reach another side's original HQ.
2. Any weapon could ever damage any unit or destructible building, including its owner's, or any demolition is possible. Either could change who has units or production.
3. Any unit is at or can reach another player's building or one of its exits, including a teammate's and the airspace over an Airfield, since occupying or sealing it could end that player's production.

Otherwise the match is a permanent stalemate.

| Question | Handling |
| --- | --- |
| Frozen or blocked producers | Assume they are released if any unit could ever leave or be removed |
| Hidden units, cargo and aircraft aboard | Included, since the host checks true positions |
| Anything the method does not model | Counts as possible, so play goes on |
| Special case: everyone must skip forever | No actor has a legal action, and no order, payment, release or other event is pending. The same assumptions apply |

- **Why three are enough** A win needs an elimination. That takes an HQ capture (1), or losing every unit (2) and all production. An HQ can stop only by being occupied or sealed (3), and an operational one pays forever, so spending or gifts alone cannot end production.
- **Cost** Look for a quick reason to play on first, such as an operational HQ with an open exit whose Engineer has a land route, or any armed unit that can reach a target. Run the full method only without one, and again only after ownership, terrain, units or producers change.
- **Effect** Since an operational HQ can keep training Engineers, proofs will be rare. The [tick limit](../rules/multiplayer.md#match-settings) and [draw votes](../rules/multiplayer.md#votes) remain the practical way out of a match that only seems stuck.
- **Tests** Every proved draw on tiny maps is checked by trying all sequences up to a set length. Any win found is a failure. Written cases include adjacent but harmless forces, islands with no transports, a sealed HQ, cargo and undelivered orders.
