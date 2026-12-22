# Tests, benchmarks and milestones

[Index](../INDEX.md) · [R13](../rounds/13.md) · [README milestones](../../README.md) · [Gameplay testing register](../GAMEPLAY_CALLBACKS.md)

## Releases

**13.50** Six README milestones lead to the first playtest, as confirmed in [J17](../reviews/round-10-audit.md#decisions).

| Release | Contents |
| --- | --- |
| Prototype | Internal. The first small match and basic editor |
| Minimum playable version | Internal. Full roster and economy with fog on one device |
| First playtest | After milestone 6, with every item marked **Playtest** |
| Early access | The playtested game with fixes, finished art and macOS |
| Full release | Adds [scenarios and challenges](../rules/ai.md#after-the-first-playtest) (**11.41, 11.43**) |
| Later update | The [campaign](../rules/ai.md#after-the-first-playtest) (**11.44**), so it cannot delay the release |

Declined: a full release that waits for the campaign, and skipping early access.

## Tests

**13.47 Default** Run on every change with [one command](platform.md#one-command), without graphics unless noted. **Revision at stage 0** The build service runs them on Windows and Linux for version tags only, replacing both systems for every change. A fault on the other system can stay unseen until the next tag.

| Kind | Proves |
| --- | --- |
| Rule tests | Each worked example in the [rules](../design-decisions.md) and [audits](../reviews/round-12-audit.md), named after its decision number |
| **Repeat test** | Same start and commands give the same state fingerprint after every command, on both systems, in any build and with any number of threads |
| **Hidden twin test** | Two matches differ only in something one player cannot know. Every byte sent to that player and every AI command from that seat stay the same, apart from [allowed timing](../rules/visibility.md#forecast). Covers [12.1](../rules/interface.md#cues-and-hidden-information) and [11.1](../rules/ai.md#fairness) |
| Random play | Random legal commands on random maps. No crash, balances add up, IDs stay unique, supply is never negative |
| Undo | Undo equals replaying the group without that action, except for [memory](simulation.md#undo) |
| Exactly once | Repeat, delay, drop and reorder messages, and close the program at every point of a transfer, refund and save |
| [Late deployment](information.md#late-deployments) | A unit deploys in a hidden turn, then is seen, attacked or neither. Owner, teammate and opponent each get it at the right time and in order |
| Online | Several clients in one program with simulated delay and loss. Host drop in every phase, return, second drop, takeover and 30-day expiry |
| Recovery and stalemate | The [comparisons](endings.md) with full searches |
| Files | Old saves, maps and replays still open. Damaged and hostile files are refused safely |
| Screens | Automated clicks through each screen by keyboard, mouse and gamepad, plus stored pictures of key screens at 80% and 200% |
| Long runs | AI-only matches overnight on every [first playtest map](../rules/maps.md#first-playtest-maps), looking for stalls, crashes and overruns |

## Performance targets

**13.48 Default** All values are provisional until measured. The minimum computer is a four-core PC from about 2018 with 8 GB of memory and a basic graphics card with Vulkan or DirectX 12. Find one to test on by stage 5.

| Measure | Target |
| --- | --- |
| Drawing, [eight-player map](../rules/maps.md#first-playtest-maps) with 480 units and buildings | 60 frames a second at 1080p, never under 30 |
| Largest map, 96 × 96 | 30 frames a second |
| Order to first response on one device | 0.1 seconds |
| Preview while moving the pointer | One frame |
| Result check, including [stalemate](endings.md#stalemate-proof) | 0.1 ms when a quick reason settles it, 5 ms after a change that needs more, 100 ms at most |
| Threat map with 100 visible enemies | 10 ms |
| [AI gap](ai.md#work-budget) | Under 1 second in the normal case |
| Opening a late save | 3 seconds |
| [Supply ceiling](../rules/supply.md#budget), eight players at 200 | Playable. Record every measure above |
| Online upload for a player host with eight players | 1 megabit a second on average |

Run the benchmarks weekly and at the end of each stage. Compare with the last results on the same computer.

## README conflicts

**13.51** Milestones in the [README](../../README.md) predate many rules, which [govern](../design-decisions.md). All 18 updates below were approved and made in the [Round 13 audit](../reviews/round-13-audit.md#decisions).

| README | Conflict | Change |
| --- | --- | --- |
| 1 Headless Bevy app | The simulation is a [plain library](platform.md#boundaries) | "Build the simulation as a Rust library with a command line tool" |
| 1 Ties by stable ID | [Speed, then seeded priority](../rules/scheduling.md#tick-order) | Link the tick order |
| 1 Delay formula | Leaves out [saved AP](../rules/scheduling.md#delay) | Link the delay rule and add an AP example |
| 1 One actor at a time | [Groups](../rules/scheduling.md#groups) act together | Add groups, shared deadline and undo |
| 1 Forecast updates after each action | [Frozen](../rules/visibility.md#forecast) until the next visible activation | "Refresh when a visible activation begins" |
| 1 Yellow flash for skips | [Rest](../rules/scheduling.md#rest) adds a second kind of skip | Mention Rest |
| 1 Stalemate if no actor or event can change the state | [B2](../rules/victory.md#draws) also covers matches nobody can win | Link B2 and the [proof](endings.md#stalemate-proof) |
| 2 One move, then one action or Wait | [1–3 AP](../rules/activation.md#actions), several moves, attack ends the activation | Link the AP rules |
| 1 Tank and base per side | A base is an [HQ](../rules/maps.md#starts). Producers come in [stage 5a](plan.md#stage-5a--economy-and-buildings) | "An HQ, Infantry and Tank per side" |
| 1 Exit test with unaffordable production | Production comes in milestone 5 | Move it to the exit test of 5 |
| 4 Uphill range bonus, attack modifiers by height | Height changes [sight only](../rules/lines.md#range) | "Prototype uphill sight" |
| 4 Terrain list | Missing [Hill, Mountain, Beach and Urban](../rules/terrain.md#ground) | Link the terrain table |
| 4 Fog off reveals everything | [Balances, orders and hidden loads](../rules/multiplayer.md#match-settings) stay private | Add the exceptions |
| 5 Area-effect buildings | [No armed buildings](../rules/buildings.md#facilities) | "Income, production and Radar" |
| 5 One upgrade branch, effect undecided | [One advanced tier per producer](../rules/buildings.md#upgrades), existing units unchanged | State the rule |
| 5 Unit table | Upgrades belong to producers, not units. Missing Engineer, Mortar, transports, Helicopter and others. Electronic Warfare is [deferred](../rules/roster.md#air) | Replace with a link to the roster |
| 6 Authoritative host | A [player host or dedicated server](online.md#who-runs-a-match), through the relay | Link the online topic |
| 6 Order of work | AI, online, full editor and lessons are one large step | Link the [staged plan](plan.md) |

## Store release

**13.52 Later** Playtest builds are plain downloads for invited people. Decide on a store before early access. [Steam](https://partner.steamgames.com/doc/gettingstarted/appfee) charges $100 for each game (checked 2026-12-22). Unsigned Windows programs may show a warning, so decide then whether to buy a signing certificate.
