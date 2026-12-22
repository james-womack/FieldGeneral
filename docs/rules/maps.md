# Maps and map editor

[Index](../INDEX.md) · [R10](../rounds/10.md) · [Map tests](../playtesting/maps.md)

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

- Each player has exactly one original [HQ](buildings.md#facilities). It trains [Engineers](buildings.md#facilities) (**10.3**), and one HQ payment covers the price even at 0 starting money. With an open [exit](deployment.md#exits) it alone provides [recovery](victory.md#recovery) from zero units.
- **10.3–10.4** Only the HQ is required on every map. The map maker chooses any other starting buildings and units. The editor offers these suggested starts to place and then change freely. **Provisional** Standard is listed first.

| Suggested start | Buildings | Units | Supply |
| --- | --- | --- | ---: |
| Standard | HQ, Barracks, Factory | 2 Infantry, 1 Engineer | 3 |
| HQ only | HQ | 1 Engineer | 1 |
| Coastal | Standard plus naval yard | Standard plus Lander | 5 |
| Developed | Standard plus City and Refinery | Standard plus Humvee and Tank | 9 |

- The host sets [starting money](multiplayer.md#match-settings), the same for every player (**9.19**). A map cannot change it.
- Starting units must fit the player's starting [supply](supply.md#budget) and stand on terrain they can enter, one per slot. Units and buildings begin their full [first delay](scheduling.md#delay) at tick 0.

## Knowledge at match start

With [fog off](multiplayer.md#match-settings) everything on the board is known, with the usual [exceptions](multiplayer.md#match-settings). With fog on, every player's [last seen map](visibility.md#observation) starts as follows.

- **10.5** All terrain, elevation and bridges as placed.
- **10.6** Every building with its owner, including enemy HQs and neutral buildings, and every Oil Well, as placed. Enemy starting units stay hidden unless seen.
- Later unseen changes, [claims](economy.md#privacy) and enemy orders follow normal fog.

## Placement

- Buildings, including HQs and neutral ones, follow [7.13](buildings.md#construction) at setup. Plains or Road only, one per tile, never on an Oil Well tile, beach, urban tile, bridge or water. A naval yard needs orthogonally adjacent water.
- HQs and [Oil Wells](economy.md#claims) exist only where the map places them. Every Oil Well starts unclaimed, even under a starting unit.
- **10.7** Oil Wells go on Plains, Road, Desert, Beach, Hill or water, including water under a bridge. Never on Forest, Swamp, Mountain, Urban or a bridge deck.
- **10.8 provisional** The editor suggests two Oil Wells per player, one close to each start and one between players. Any number is allowed.
- **10.9 provisional** The editor suggests one neutral City or Refinery per player, placed between players. Any number and any type except an HQ can be neutral, under the normal [capture](buildings.md#capture) and [protection](buildings.md#damage-and-removal) rules.
- **10.10** All orthogonally connected water shares one height, including water under bridges. Separate bodies can differ. Ships need no climbing rule.
- **10.11** [Bridges](terrain.md#bridges) cross water only, in a straight line of any length and width, with land at both ends. A wide bridge can narrow along its length, down to one tile for a chokepoint. No bends, junctions or crossings. Touching deck tiles form one bridge with one flat height, set by its highest bank. Units move between its lanes as on any Road.

## Validation

**10.12** Only errors stop a map from being played. Warnings never do, and unfinished maps can always be saved.

| Error | Warning |
| --- | --- |
| A size outside the [limits](#size) | A [bridge](terrain.md#bridges) bank two levels below the deck, which vehicles cannot climb |
| A seat without exactly one HQ | No land route between opposing HQs (**10.13**) |
| Building, Oil Well, water or bridge [placement](#placement) that breaks a rule | A naval yard on water too small to reach anything useful |
| A starting unit on illegal terrain or in a taken slot, or units above starting [supply](#starts) | A producer other than the HQ with only one open exit |
| An HQ with fewer than two open exits, or another starting producer with none (**10.14**) | An enemy able to attack a starting building or unit on its first activation |
| A bridge with no end that ground units can use | |
| A side that can never reach an enemy HQ (**10.13**) | |

- **10.13** Separated islands are allowed when each side can reach an enemy HQ with a foot unit, using what it starts with or can build. Count naval yards, Airfields, transports and clearing. This avoids a [permanent stalemate](victory.md#draws) from the start. Losing transports later is a normal risk, since they can be replaced.
- **10.14 provisional** An open exit is legal for that producer under [exit rules](deployment.md#exits), without a neutral or other player's building or an enemy unit on it. The player's own starting units do not close it.

- **10.15 provisional** Compare every seat's starting units and buildings, distance to enemies, Oil Wells, neutral sites and building space. Warn when any differs by more than 20%, and mark the map **Uneven** in the [lobby](multiplayer.md#joining). Uneven maps stay playable.

## Seats

- **10.16** Each map has a fixed number of seats from two to eight, one per HQ. It can mark team areas.
- With fewer players, remove each unused seat's HQ and units and turn its other buildings [neutral](buildings.md#capture) before the start. [Opening knowledge](#knowledge-at-match-start) shows the result.
- Starts are random. If every human player in the lobby agrees, they choose starts instead. Random starts keep teammates together in marked team areas where the teams fit.
- Repeat the [checks](#validation) for the seats and teams actually in play. Errors stop the start and warnings show in the lobby.

## First playtest maps

**10.17 provisional** Four maps.

| Map | Size | Seats | Tests |
| --- | --- | ---: | --- |
| Land duel | 24 × 24 | 2 | Ground combat, economy and HQ capture |
| Island duel | 24 × 24 | 2 | Ships, transports, aircraft and separated starts |
| Coast and bridges | 32 × 32 | 4 | Free-for-all, 2v2, 1v3, naval support and chokepoints |
| Eight players | 48 × 48 | 8 | Turn waits, large teams, supply and performance |

## Editor

**10.18** Every player can open the editor from the main menu in the first playtest, with the full tools including [symmetry, random maps, sharing and versions](../rounds/10.md). The first playtest waits for them.

Painting terrain keeps elevation and changing elevation keeps terrain, as in [terrain](terrain.md#ground). Levels run from −3 to +3.

- **10.19 provisional** Terrain brushes 1, 3 and 5 tiles wide, line, rectangle and fill.
- **10.20 provisional** Raise, lower, set and smooth height with the same shapes. Changing a water tile's height changes its whole connected body. Joining two bodies levels both to the height of the larger one, so [water heights](#placement) stay valid.
- **10.21** Select an area to copy, move, rotate, flip, clear, swap terrain or change owner. Save any selection as a stamp in a personal library and reuse it on any map.
- **10.19** An edit that leaves a building, unit or Oil Well on terrain it cannot use removes that object. An alert names what was removed and offers to undo back to just before that edit.
- **10.22 provisional** Undo and redo the last 100 steps. One brush stroke or bulk edit, with its removals, is one step. Closing the map clears the steps.
- **10.23** Test play starts a match on the current map, saved or not, and returns to the editor with the map unchanged. Choose which seats to control and leave the rest to [AI](../rounds/11.md). Adjust fog, money and other [match settings](multiplayer.md#match-settings). [Errors](#validation) still block it.
- **10.24** Only Save changes the stored map. A separate automatic backup every few minutes (**provisional**) allows recovery after a crash.
- **10.25** Live symmetry repeats each edit across two or four matching sections by mirror or rotation, including heights, starts, Oil Wells and buildings. Turn it on or off at any time. Quarter turns need a square map. For eight seats, each of four sections holds two starts.

## Random maps

- **10.26** Generate in the lobby or the editor. Choose size, seats, [suggested start](#starts) and the amount of water, hills and forest. Results follow the [placement](#placement) suggestions, and the editor can change them like any other map.
- Starts are symmetric by default, using the [symmetry sections](#editor). With symmetry off, or for seat counts that do not divide evenly into the sections, a generated map must pass the [20% comparison](#validation). Every generated map must be free of errors.
- **10.27** Show the seed and allow typing one in. The same seed, choices and generator version give the same map. An update may change what old seeds produce, so saving keeps a favorite. Never derive it from the hidden [match seed](scheduling.md#tick-order) or reveal that seed.

## Sharing and versions

- **10.28** Joining a [lobby](multiplayer.md#joining) sends its map automatically. Maps can also be exported and imported as files. No public library in the first version. Reconsider it together with public lobbies (**9.33**).
- Anyone can keep a received map and edit their own copy. Copies credit the original maker by name. Repeat the [checks](#validation) on every received or imported map.
- **10.29** Each Save makes a numbered version. Keep the last 10 (**provisional**) and allow restoring any of them. The lobby shows the version in play. Changing the map or its version in the lobby clears every Ready mark (**9.38**).
- Matches, [saves](multiplayer.md#saves) and [replays](results.md#summary) always keep the exact version they started with, even after edits or deletion.
- If a game update makes a map break a rule, it still opens in the editor with its errors marked. [Round 13](../rounds/13.md) sets the file format and conversion.

## Deferred

- **10.30** Special objectives, such as holding a site, surviving or protecting a unit, until after the first playtest. HQ capture and elimination remain the only [ways to win](victory.md#elimination).
- **10.31** Scenarios and scripts until [Round 11](../rounds/11.md), alongside campaigns, challenges and tutorials.
