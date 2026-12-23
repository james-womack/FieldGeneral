# Maps and map editor

[Index](../INDEX.md) · [R10](../rounds/10.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [AI](ai.md) · [Map tests](../playtesting/maps.md) · Built by [Saves, replays and maps](../architecture/storage.md), [Simulation](../architecture/simulation.md), [Tests](../architecture/delivery.md)

All numbers are provisional.

## Size

**10.1 provisional** Each side is 12 to 96 square tiles. Sides can differ.

**10.2 provisional** Six standard sizes. Count all players for uneven teams, so 1v3 counts as four. Suggested players guide the choice and never restrict it.

| Standard size | Suggested players | Tiles per player |
| --- | --- | --- |
| 24 × 24 | 2 | 288 |
| 32 × 32 | 2–4 | 256–512 |
| 40 × 40 | 3–6 | 267–533 |
| 48 × 48 | 5–8 | 288–461 |
| 56 × 56 | 6–8 | 392–523 |
| 64 × 64 | 7–8 | 512–585 |

## Starts

- Each player has exactly one original [HQ](buildings.md#facilities). It trains [Engineers](buildings.md#facilities) (**10.3**), and one HQ payment covers the price even at 0 starting money. While operational with an open [exit](deployment.md#exits), it alone provides [recovery](victory.md#recovery) from zero units. An enemy occupying it or closing every exit removes that protection (**[J3](../reviews/round-10-audit.md#findings)**).
- **10.3–10.4** Only the HQ is required on every map. The map maker chooses any other starting buildings and units. The editor offers these suggested starts to place and then change freely. **Provisional** Standard is listed first.

| Suggested start | Buildings | Units | Supply |
| --- | --- | --- | ---: |
| Standard | HQ, Barracks, Factory | 2 Infantry, 1 Engineer | 3 |
| HQ only | HQ | 1 Engineer | 1 |
| Coastal | Standard plus naval yard | Standard plus Lander | 5 |
| Developed | Standard plus City and Refinery | Standard plus Humvee and Tank | 9 |

- The host sets [starting money](multiplayer.md#match-settings), the same for every player (**9.19**). A map cannot change it.
- Starting units must fit the player's starting [supply](supply.md#budget) and stand on terrain they can enter, one per slot. **[J4](../reviews/round-10-audit.md#findings)** Place them as [deployment](deployment.md#exits) would. Submarines start surfaced, aircraft parked on their own Airfield or airborne elsewhere, and no unit starts aboard a craft, beached or on a neutral or other player's building. Buildings start at full health and basic [tier](buildings.md#upgrades). Units and buildings begin their full [first delay](scheduling.md#delay) at tick 0.

## Knowledge at match start

With [fog off](multiplayer.md#match-settings) everything on the board is known, with the usual [exceptions](multiplayer.md#match-settings). With fog on, every player's [last seen map](visibility.md#observation) starts as follows.

- **10.5** All terrain, elevation and bridges as placed.
- **10.6** Every building with its owner, including enemy HQs and neutral buildings, and every Oil Well, as placed.
- **10.6, revision [J16](../reviews/round-10-audit.md#decisions)** Each enemy starting unit not in sight begins as a [last seen marker](visibility.md#observation) on its starting tile, replacing enemy starting units that stayed hidden. Everyone receives the [map](#sharing-and-versions), so its starting units are no secret. Normal marker rules apply. A marker never moves, gives no timeline entry and cannot be targeted.
- Later unseen changes, [claims](economy.md#privacy) and enemy orders follow normal fog.

## Placement

- Buildings, including HQs and neutral ones, follow [7.13](buildings.md#construction) at setup. Plains or Road only, one per tile, never on an Oil Well tile, beach, urban tile, bridge or water. A naval yard needs orthogonally adjacent water.
- HQs and [Oil Wells](economy.md#claims) exist only where the map places them. Every Oil Well starts unclaimed, even under a starting unit.
- **10.7** Oil Wells go on Plains, Road, Desert, Beach, Hill or water, including water under a bridge. Never on Forest, Swamp, Mountain, Urban or a bridge deck.
- **10.8 provisional** The editor suggests two Oil Wells per player, one close to each start and one between players. Any number is allowed.
- **10.9 provisional** The editor suggests one neutral City or Refinery per player, placed between players. Any number and any type except an HQ can be neutral, under the normal [capture](buildings.md#capture) and [protection](buildings.md#damage-and-removal) rules.
- **10.10** All orthogonally connected water shares one height, including water under bridges. Separate bodies can differ. Ships need no climbing rule.
- **10.11** [Bridges](terrain.md#bridges) cross water only, in a straight line of any length and width, with land at both ends. A wide bridge can narrow along its length, down to one tile for a chokepoint. No bends, junctions or crossings. Touching deck tiles form one bridge with one flat height, set by its highest bank. Units move between its lanes as on any Road. **[J6](../reviews/round-10-audit.md#findings)** Banks are the land tiles at its two ends. Land beside the deck never sets its height, and normal step limits apply there. The deck can never be lower than the water under it.

## Validation

**10.12** Only errors stop a map from being played. Warnings never do, and unfinished maps can always be saved.

| Error | Warning |
| --- | --- |
| A size outside the [limits](#size) | A [bridge](terrain.md#bridges) bank two levels below the deck or on Mountain, which vehicles cannot use |
| A seat without exactly one HQ | No land route between opposing HQs (**10.13**) |
| Building, Oil Well, water or bridge [placement](#placement) that breaks a rule | A naval yard on water too small to reach anything useful |
| A starting unit on illegal terrain, in a taken slot or on a building it does not own, or units above starting [supply](#starts) | A producer other than the HQ with only one open exit |
| An HQ with fewer than two open exits, or another starting producer with none (**10.14**) | An enemy able to attack or start [capturing](buildings.md#capture) a starting building, or attack a starting unit, on its first activation (**[J5](../reviews/round-10-audit.md#findings)**) |
| A bridge with an end that has no bank tile foot units can use (**[J13](../reviews/round-10-audit.md#decisions)**) | |
| An HQ that cannot reach every enemy HQ (**10.13**) | |

- **10.13, revision [J12](../reviews/round-10-audit.md#decisions)** Separated islands are allowed when every player can reach every enemy HQ with a foot unit, starting from only an HQ and the Engineers it trains. Count every other HQ as an enemy, since teams are set in the lobby. Count land routes, clearing, naval yards and Airfields they can build, and the transports those produce. Ignore other starting buildings and units, which can be lost for good. This replaces needing a route to only one enemy HQ by any means, and avoids a [permanent stalemate](victory.md#draws) from the start. Losing transports later is a normal risk, since they can be replaced.
- **10.14 provisional** An open exit is legal for that producer under [exit rules](deployment.md#exits), without a neutral or other player's building or an enemy unit on it. The player's own starting units do not close it. Airfields use their own tile or airspace, so they always pass.

- **10.15 provisional** Compare every seat's starting units and buildings, distance to enemies, Oil Wells, neutral sites and building space. Warn when any differs by more than 20% of the larger value (**[N24](../reviews/round-13-audit.md#findings)**), and mark the map **Uneven** in the editor. The [lobby](multiplayer.md#joining) marks it by the [seats in play](#seats). Uneven maps stay playable.

## Seats

- **10.16** Each map has a fixed number of seats from two to eight, one per HQ. It can mark team areas.
- With fewer players, remove each unused seat's HQ and units and turn its other buildings [neutral](buildings.md#capture) before the start. [Opening knowledge](#knowledge-at-match-start) shows the result.
- Starts are random. If every human player in the lobby agrees, they choose starts instead. Random starts keep teammates together in marked team areas. **[J15](../reviews/round-10-audit.md#decisions)** A team too big for an area fills it, then takes the nearest free seats.
- **[J14](../reviews/round-10-audit.md#decisions)** Draw random starts when the match begins, never earlier. Among draws that follow the team areas, use only ones that pass the [20% comparison](#validation) if any exist. Mark the map **Uneven** in the lobby only if none do.
- When players choose their starts, compare the chosen seats instead. Leaving seats empty never creates an [error](#validation), so a valid map stays valid for any number of players. Warnings show in the lobby.
- [Uneven teams](multiplayer.md#teams) are marked separately from uneven maps.

## First playtest maps

**10.17 provisional** Four maps.

| Map | Size | Seats | Tests |
| --- | --- | ---: | --- |
| Land duel | 24 × 24 | 2 | Ground combat, economy and HQ capture |
| Island duel | 24 × 24 | 2 | Ships, transports, aircraft and separated starts |
| Coast and bridges | 32 × 32 | 4 | Free-for-all, 2v2, 1v3, naval support and chokepoints |
| Eight players | 48 × 48 | 8 | Turn waits, large teams, supply and performance |

## Maps of the game

Requested at stage 3: a few maps around land, sea and air, and a few open to any workable strategy. Both sides have the same land and army.

| Map | Size | Theme | Comes with |
| --- | --- | --- | --- |
| Crossroads | 12 × 12 | Short and open, for a first match | Stage 2 |
| Tank Country | 20 × 16 | **Land** Wide desert and a highway for Tanks | Stage 3 |
| Three Ways | 20 × 18 | **Any strategy** Woods in the north, a town in the middle, open desert in the south | Stage 3 |
| High Pass | 24 × 16 | **Any strategy** Mountains with a road through, a swamp and a wood as ways around, and Infantry can climb over | Stage 3 |
| Island Chain | 24 × 16 | **Sea** Two home islands with a Naval Yard each and small islands between. No way by land | Stage 3 |
| Two Ridges | 24 × 16 | **Air** An Airfield for each side, with mountains between that slow down everyone on the ground | Stage 3 |
| Four Corners | 32 × 32, 4 seats | **Any strategy** An HQ in each corner, a Naval Yard for each | Stage 3 |
| Free for All | 48 × 48, 8 seats | **Any strategy** Two HQs on each side of a large map | Stage 3 |

Every map can be played by fewer people than it has [seats](#seats). At stage 3 the lobby's **Seats** setting either follows the players' order or draws the seats, and the host decides instead of all players agreeing.

## Editor

**10.18** Every player can open the [editor](screens.md#map-editor-screens) from the main menu in the first playtest, with the full tools including [symmetry, random maps, sharing and versions](../rounds/10.md). The first playtest waits for them. **[J17](../reviews/round-10-audit.md#decisions)** The basic editor is built right after the first small match, as [README milestone 3](../../README.md). Later milestones add tools for their own features, and the first playtest follows milestone 6.

Painting terrain keeps elevation and changing elevation keeps terrain, as in [terrain](terrain.md#ground). Levels run from −3 to +3.

- **10.19 provisional** Terrain brushes 1, 3 and 5 tiles wide, line, rectangle and fill.
- **10.20 provisional** Raise, lower, set and smooth height with the same shapes. Changing a water tile's height changes its whole connected body. Joining two bodies levels both to the height of the larger one, so [water heights](#placement) stay valid. At equal size keep the lower height (**provisional**).
- **10.21** Select an area to copy, move, rotate, flip, clear, swap terrain or change owner. Save any selection as a stamp in a personal library and reuse it on any map. **[J8](../reviews/round-10-audit.md#findings)** Pasted objects keep their seat. If the map lacks that seat, treat them as in an [unused seat](#seats).
- **10.19** An edit that leaves a building, unit or Oil Well on terrain it cannot use removes that object. An alert names what was removed and offers to undo back to just before that edit. **[J7](../reviews/round-10-audit.md#findings)** This covers only an object whose own tile no longer allows it, including a bridge tile whose water was painted over. Anything broken by a neighboring tile stays and shows as an [error](#validation), such as a naval yard without water or a bridge without a bank.
- **10.22 provisional** Undo and redo the last 100 steps. One brush stroke or bulk edit, with its removals, is one step. Closing the map clears the steps.
- **10.23** Test play starts a match on the current map, saved or not, and returns to the editor with the map unchanged. Choose which seats to control, or none, and leave the rest to [AI](ai.md#maps-and-test-play) (**11.39**). Adjust fog, money and other [match settings](multiplayer.md#match-settings). [Errors](#validation) still block it. **[J11](../reviews/round-10-audit.md#findings)** Test play leaves no save, result or replay and keeps the undo steps.
- **10.24** Only Save changes the stored map. A separate automatic backup every few minutes (**provisional**) allows recovery after a crash.
- **10.25** Live symmetry repeats each edit across two or four matching sections by mirror or rotation, including heights, starts, Oil Wells and buildings. Turn it on or off at any time. Quarter turns need a square map. For eight seats, each of four sections holds two starts. **[J8](../reviews/round-10-audit.md#findings)** A tile on the center line or center point matches itself, so it can hold terrain, Oil Wells and neutral buildings but nothing owned by a player. One edit with all its copies and removals is one undo step.

## Random maps

- **10.26** Generate in the lobby or the editor. Choose size, seats, [suggested start](#starts) and the amount of water, hills and forest. Results follow the [placement](#placement) suggestions, and the editor can change them like any other map.
- Starts are symmetric by default, using the [symmetry sections](#editor). With symmetry off, or for seat counts that do not divide evenly into the sections, a generated map must pass the [20% comparison](#validation). Every generated map must be free of errors. **[J9](../reviews/round-10-audit.md#findings)** If the choices allow no such map, say so and ask for different choices.
- **10.27** Show the seed and allow typing one in. The same seed, choices and generator version give the same map. An update may change what old seeds produce, so saving keeps a favorite. Never derive it from the hidden [match seed](scheduling.md#tick-order) or reveal that seed. The same applies to the draw for [random starts](#seats) (**[J9](../reviews/round-10-audit.md#findings)**).

## Sharing and versions

- **10.28** Joining a [lobby](multiplayer.md#joining) sends its map automatically. Maps can also be exported and imported as files. No public library in the first version. Reconsider it together with public lobbies (**9.33**).
- Anyone can keep a received map and edit their own copy. Copies credit the original maker by name. Repeat the [checks](#validation) on every received or imported map, before its player can be Ready (**[J10](../reviews/round-10-audit.md#findings)**).
- **10.29** Each Save makes a numbered version. Keep the last 10 (**provisional**) and allow restoring any of them. **[J10](../reviews/round-10-audit.md#findings)** Restoring saves the old map as a new version, so numbers are never reused. A lobby stays on its chosen version until the host picks another, even if the map is saved, restored or deleted meanwhile. The lobby shows the version in play. Changing the map or its version in the lobby clears every Ready mark (**9.38**).
- Matches, [saves](multiplayer.md#saves) and [replays](results.md#summary) always keep the exact version they started with, even after edits or deletion.
- If a game update makes a map break a rule, it still opens in the editor with its errors marked. See the [file format and conversion](../architecture/storage.md#maps).

## Deferred

- **10.30** Special objectives, such as holding a site, surviving or protecting a unit, until after the first playtest. HQ capture and elimination remain the only [ways to win](victory.md#elimination).
- **10.31** Scenarios with [simple triggers](ai.md#after-the-first-playtest) until after the first playtest, followed by challenges and then a campaign (**11.41–11.44**). [Guided lessons](ai.md#single-player) need neither and are in the first playtest.
