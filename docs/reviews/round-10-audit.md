# Round 10 consistency audit

[Resume](../INDEX.md#resume) · [Round 10 decisions](../rounds/10.md) · [Prior audit](round-9-audit.md)

**Complete.** J1–J11 apply existing rules. J12–J17 decided. No open decisions. Written scenarios only. No playtest results.

## Decisions

| Finding | Question | Status |
| --- | --- | --- |
| Major J12 | Can a legal map become unwinnable? [10.13](../rules/maps.md#validation) needs a route to only one enemy HQ and counts starting transports that may be impossible to replace | **Approved:** [every player must reach every enemy HQ](../rules/maps.md#validation) from only an HQ and its Engineers. Revises 10.13 |
| Major J13 | Is a bridge with one unusable end an error? The deck matches its highest bank, so the [10.12](../rules/maps.md#validation) error for no usable end can never occur | **Approved:** [an error](../rules/maps.md#validation). Both ends need a bank that foot units can use |
| Major J14 | How can the lobby check the [seats in play](../rules/maps.md#seats) and mark a map Uneven before random starts are drawn? | **Approved:** [draw at match start, preferring even arrangements](../rules/maps.md#seats). Uneven shows in the lobby only if no even draw exists |
| Minor J15 | Where does a team go when it is too big for a marked [team area](../rules/maps.md#seats)? | **Approved:** [fill the area, then the nearest free seats](../rules/maps.md#seats) |
| Major J16 | [10.6](../rules/maps.md#knowledge-at-match-start) hides enemy starting units, but [10.28](../rules/maps.md#sharing-and-versions) gives everyone the map, which shows them in the editor | **Decided:** [mark them at match start](../rules/maps.md#knowledge-at-match-start) as last seen. Revises 10.6. Showing them only in the lobby preview was declined |
| Major J17 | [10.18](../rules/maps.md#editor) makes the first playtest wait for the full editor, but the [README](../../README.md) put the editor at milestone 5 and the lobby and AI at 6 | **Decided:** [move the basic editor to milestone 3](../rules/maps.md#editor), with later milestones adding tools. The first playtest follows milestone 6. Keeping the README order was declined |

## Findings

- **Major J1** — Several tests still assumed HQs cannot produce. [Recovery, third-party and stalling](../playtesting/victory.md#victory) tests, [replacement, contention](../playtesting/economy.md#orders-and-deployment) and [P8](../playtesting/economy.md#construction) now occupy or seal the HQ first. The [R7 audit](round-7-audit.md) note is marked superseded, and [7.11](../rules/buildings.md#construction) no longer counts the HQ among buildable producers.
- **Minor J2** — One [HQ](../rules/buildings.md#facilities) payment equals the Engineer price, so an operational HQ almost never skips. Ordering also delays its next payment. Both now stated, and [P12](../playtesting/maps.md#hq-engineers) measures the added time.
- **Minor J3** — [Starts](../rules/maps.md#starts) promised recovery from an open exit alone. An occupied HQ cannot produce, so it must also be operational.
- **Major J4** — [Starting units](../rules/maps.md#starts) could begin on an enemy HQ, inside a craft or submerged. They now follow deployment placement. Starting buildings have full health and basic tier, since [upgrades](../rules/buildings.md#upgrades) are bought in play.
- **Minor J5** — The first-activation [warning](../rules/maps.md#validation) missed an enemy foot unit close enough to start a capture.
- **Major J6** — [Bridges](../rules/maps.md#placement) could sit below their own water, and land beside a wide deck could count as a bank and raise it. Vessels must fit [underneath](../rules/terrain.md#bridges), and only the two ends are banks.
- **Major J7** — [Editor removals](../rules/maps.md#editor) did not cover bridges or objects broken by a neighboring edit. Only an object on a tile that no longer allows it is removed. The rest show as errors.
- **Minor J8** — [Live symmetry](../rules/maps.md#editor) had no rule for center tiles, which cannot belong to two players. Stamps had none for seats the map lacks. These now follow [unused seats](../rules/maps.md#seats).
- **Minor J9** — [Random maps](../rules/maps.md#random-maps) had no outcome when the choices allow no valid map, such as eight seats on 12 × 12. Random starts now also stay independent of the [match seed](../rules/scheduling.md#tick-order).
- **Major J10** — Restoring a [version](../rules/maps.md#sharing-and-versions) could give two different maps the same number, and saving mid-lobby could change a map players had marked Ready. Both closed.
- **Minor J11** — [Test play](../rules/maps.md#editor) would have pushed real matches out of the [last 20 replays](../rules/results.md#summary) and left [saves](../rules/multiplayer.md#saves). It now keeps neither. The [opening knowledge test](../playtesting/maps.md) no longer mentions blind fire, which [targeting](../rules/combat.md#targeting) forbids.

## Trace results

| Check | Result |
| --- | --- |
| I1 HQ Engineers | J1–J3. Otherwise consistent. Occupation freezes HQ orders and income. Capture refunds the orders, then original HQ loss removes the money. A former HQ never trains. At zero units an occupied or fully sealed HQ gives no recovery, so attackers can finish without capturing. An affordable HQ order means the all-skip stalemate test rarely applies, and [B2](../rules/victory.md#draws) still does. AI takeover keeps HQ orders. |
| I2 HQ-only start at 0 money | J12. Otherwise consistent. The HQ pays 150 at tick 12 and 300 in total by tick 20, enough for a Barracks. An island start can build an Airfield and Transport Copter, which ignore cliffs and beaches. |
| I3 Opening knowledge | J4 and J16. Otherwise consistent. Every Oil Well starts unclaimed, so showing them reveals no [claim](../rules/economy.md#privacy). Later changes follow the last seen map. With fog off nothing needs marking. |
| I4 Seats | J14 and J15. Otherwise consistent. Exits already exclude every other player's building, so turning one neutral never closes a new exit. Removing an HQ can only open one. |
| I5 Oil Wells | Consistent. Only Forest and Swamp can be cleared and neither can hold an Oil Well, so terrain changes never touch one. A beached lander blocks a Beach site without holding it. Under a bridge only surface vessels hold it, never units on the deck. |
| I6 Water and bridges | J6 and J13. Otherwise consistent. Landers can still pass between bodies of different heights over a beach, one level per step. A naval yard may launch under a deck. A Carrier there cannot launch aircraft until it moves out. |
| I7 Fair play | J8, J9 and J14. Three, five or seven seats use the 20% comparison. Fixed north, east, south, west ties can slightly favor a side even on a symmetric map, already covered by the [symmetry test](../playtesting/maps.md). |
| I8 Editor | J7, J8 and J11. Otherwise consistent. A recovered backup opens as unsaved work, since only Save changes the stored map. |
| I9 Sharing | J10. Otherwise consistent. Matches, saves and replays hold their own copy, so edits, restores and deletion never reach them. |

Keep [P1–P12](../GAMEPLAY_CALLBACKS.md) for playtesting. Preserve [D1](../rules/visibility.md#observation), [B2](../rules/victory.md#draws) and [B9](../rules/scheduling.md#groups). No existing values changed. Next, when requested, [Round 11](../rounds/11.md).
