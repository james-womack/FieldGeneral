# Field General planning roadmap

Start at the review checkpoint at the top of [design decisions](design-decisions.md). The checkpoint tracks the next question. This roadmap preserves the remaining review order and topics across sessions.

## How to continue

- Ask one decision at a time using a selection dialog. Give a recommendation, a concrete example and the main tradeoff.
- Record confirmed rules and explicit revisions in [design decisions](design-decisions.md). Keep the checkpoint current and update the affected roadmap rows as reviews progress.
- Add conflicting goals and balance concerns to [gameplay callbacks](GAMEPLAY_CALLBACKS.md) with a scenario to test.
- Use the [README](../README.md) for the original concept. Confirmed decisions take precedence. Keep terrain and unit roster reviews separate.
- Stay in planning until clarification is complete. Gameplay implementation has not been authorized.

**Status key** — **Confirmed** means the listed decisions are recorded for the current review. **Mostly defined** means only specific details remain. **Partial** means some related rules are confirmed. **Open** means the topic awaits review. **Deferred** marks a decision explicitly saved for a later review. Optional features listed here are candidates. Decide whether to include them before defining their details.

## Round 4 — Combat and movement

[Existing terrain and combat rules](design-decisions.md#round-4--grid-terrain-elevation-vision-and-combat) cover the grid, movement costs, sight, cover, damage, elevation and occupancy.

| Status | Topic | Remaining decisions |
| --- | --- | --- |
| Confirmed | Building occupation | Only an actual ground unit suspends operations at End or timeout. [Owned intact buildings retain supply capacity](design-decisions.md#building-supply-confirmed). Parked aircraft and beached landers only hold the slot. Leaving permits normal undo. [A building released at zero ticks](design-decisions.md#building-suspension-during-enemy-occupation-confirmed) with unchanged ownership rejoins remaining initiative on that tick after result checks. |
| Confirmed | Movement | Minimums for playtesting are foot 2, wheeled 3 and tracked 3. [Routing and manual edits](design-decisions.md#avoid-overwatch-toggle-confirmed) reviewed. [Forced stops](design-decisions.md#forced-stops-after-passage-confirmed) charge only outward entries across movement types. Revisit all movement rules after playtesting. |
| Confirmed | Terrain | [Beaches and bridges](design-decisions.md#beaches-confirmed) reviewed. Rivers use ordinary water. Revisit additional land types, water depths and [destructible bridges](GAMEPLAY_CALLBACKS.md#destructible-bridges) after playtesting. |
| Confirmed | Elevation | [Clearance and corners](design-decisions.md#sight-over-forests-confirmed) and [airborne interactions](design-decisions.md#airborne-elevation-confirmed) reviewed. |
| Confirmed | Attack commitment | [Every executed attack](design-decisions.md#attack-commitment-confirmed) is irreversible, including empty blasts. Targeting previews remain free. |
| Confirmed | Undo | [Only dependencies lock](design-decisions.md#undo-dependencies-confirmed), including required vision, positioning, avoided damage and both transfer participants. Preserve unrelated undo and fog privacy. |
| Confirmed | Automatic skips | [Units start together](design-decisions.md#group-activation-start-confirmed). Check once before any action, even for unselected units. Later opportunities never reopen a skipped turn. |
| Confirmed | Damage | [Armor before terrain](design-decisions.md#damage-modifier-order-confirmed), minimum 1 for positive damage, explicit immunity and separate weapon targeting restrictions. |
| Confirmed | Area attacks | [Obstacle interactions](design-decisions.md#splash-through-forests-confirmed) and per-weapon domains reviewed. Require sight of the chosen [bridge impact surface](design-decisions.md#bridges-initial-playtest). Revisit special patterns after playtesting. |
| Confirmed | Health | [100 HP](design-decisions.md#unit-health-initial-playtest), full effectiveness while alive, immediate destruction at 0, no persistent wrecks. |
| Confirmed | Repairs | [Provider rules](design-decisions.md#unit-repairs-initial-playtest) reviewed. Assign eligible recipients per building and support unit in Rounds 7 and 8. |
| Confirmed | Air movement | [Landing](design-decisions.md#landing-during-movement-confirmed) can be part of the last move or ordered from overhead with AP. Success spends all remaining AP. Interception uses overwatch on movement, takeoff and touchdown. Revisit fuel after testing. |
| Confirmed | Blocked transitions | [Hidden slot contact](design-decisions.md#blocked-transitions-confirmed) on landing, diving or surfacing costs 1 AP total including approach. Apply normal reveal and undo lock. No reaction for the failed transition. |
| Confirmed | Sighting alerts | [Transitions and unloading](design-decisions.md#sightings-during-transitions-confirmed) use normal sighting pauses and undo locks. Simultaneous overwatch replaces the pause. |
| Confirmed | Naval movement | [Surface access](design-decisions.md#surface-vessel-access-initial-playtest), submerged travel and [sonar](design-decisions.md#active-sonar-confirmed) reviewed. [Diving or surfacing alone](design-decisions.md#diving-and-surfacing-confirmed) draws no overwatch. Revisit [sonar overall](GAMEPLAY_CALLBACKS.md#submarine-scanning-review) after testing. |
| Confirmed | Transportation | [Lander rules](design-decisions.md#beach-landings-confirmed) cover movement, boarding, timing, unloading, visibility, overwatch, capacity and losses. Two slots for playtesting. [Retest offshore elevation limits](GAMEPLAY_CALLBACKS.md#unloading-and-exposure). Reboarding waits for passenger activation. Eligibility in Round 8. |
| Deferred | Status effects | [Suppression deferred](GAMEPLAY_CALLBACKS.md#suppression). [Immobilization deferred](GAMEPLAY_CALLBACKS.md#immobilization). Electronic warfare moves to Round 8. [Additional temporary stat modifiers](GAMEPLAY_CALLBACKS.md#temporary-stat-modifiers) deferred until after playtesting. |

**Combined audit complete.** See the [findings and resolutions](design-decisions.md#combined-audit-of-rounds-4-and-5) for Rounds 4 and 5. Initial playtest values remain provisional. The [checkpoint](design-decisions.md#review-checkpoint--2026-12-20) tracks Round 6.

## Round 5 — Victory and elimination

| Status | Topic | Remaining decisions |
| --- | --- | --- |
| Confirmed | Victory | [HQ capture or no living units and no production](design-decisions.md#standard-two-player-victory-confirmed). Scheduled recovery, guaranteed income and [self-funded replacements](design-decisions.md#recovery-through-player-actions-confirmed) count. Exclude voluntary help from others. Check once after [simultaneous independent events](design-decisions.md#scheduled-events-before-activations-confirmed) before groups and once after each group. HQ capture wins normal ties, otherwise draw. |
| Confirmed | Capture | [Two consecutive actions](design-decisions.md#consecutive-capture-actions-confirmed) by the same foot unit, all remaining AP each. Pending until group end. Departure or destruction resets progress. [Neutralization preserves uninterrupted progress](design-decisions.md#capture-progress-ownership-confirmed) and the deadline. Warn owner on committed start even under fog. |
| Confirmed | HQ loss | [Original HQ capture eliminates its owner in free-for-all](design-decisions.md#free-for-all-hq-loss-confirmed). HQs are indestructible. |
| Confirmed | Elimination | Free-for-all uses both elimination paths. Remove surviving units immediately. Release HQ losers’ occupations before production checks. Remaining buildings neutral and inactive. Only original HQ counts for defeat. Remove unspent resources and [discard outstanding orders without refund](design-decisions.md#orders-on-elimination-confirmed). At normal victory checks use last survivor, then HQ priority, then draw. |
| Confirmed | Teams | Last team with a surviving member wins. Apply both elimination conditions individually. Free-for-all asset rules apply. Use HQ priority then draw if none survive a normal victory check. |
| Confirmed | Draws | [Permanent stalemate](design-decisions.md#permanent-stalemate-confirmed) covers unavoidable skips with no future action or provably permanent separation with no possible victory. [Group-end order](design-decisions.md#victory-timing-confirmed) is normal victory, surrenders, unanimous negotiated draw among survivors, then permanent stalemate. Optional tick limit off by default. Include final tick. No repetition draw. |
| Confirmed | Surrender | Individual surrender in duels and free-for-alls uses normal elimination. Team surrender requires all surviving teammates. Voluntary team departures use AI takeover. Replacement AI agrees with unanimous surviving humans. AI continues after last human departure. [Apply all accepted surrenders together](design-decisions.md#surrender-timing-confirmed) after normal victory and before negotiated draws. Zero survivors means a draw without HQ priority. |
| Confirmed | Post-match | [One row per player with AI takeover marked](design-decisions.md#shared-post-match-summary-confirmed). [Actual losses and enemy kills](design-decisions.md#casualty-totals-confirmed) include destroyed passengers and exclude administrative removals. [Earned resources count generated income](design-decisions.md#resources-earned-confirmed). No overall score or placements. Shared totals, all player viewpoints and all-seeing replay only after the match ends. |
| Confirmed | Individual outcomes | [Results by side](design-decisions.md#post-match-placement-confirmed). Teammates share outcomes. Only sides still in contention entering a deciding draw check receive a draw, including simultaneous losses. |

## Round 6 — Economy and resources

**Scheduled questions complete. Paused before the audit.** See the [summary, deferred dependencies and audit prompts](design-decisions.md#round-6-summary-and-audit-handoff). A confirmed topic may include provisional choices for testing.

| Status | Topic | Remaining decisions |
| --- | --- | --- |
| Confirmed | Resource system | [One currency](design-decisions.md#one-currency-confirmed) for all economic purchases. [Test spending flexibility](GAMEPLAY_CALLBACKS.md#one-currency-and-production-choices). |
| Confirmed | Generation | [HQ and controlled sites](design-decisions.md#income-sources-confirmed) pay [automatically before the skip check](design-decisions.md#automatic-income-confirmed) on their own activations, once for 0 AP. [Saving AP accelerates full payments](design-decisions.md#income-and-ap-savings-confirmed). [Payment amounts deferred to Round 8](design-decisions.md#income-amounts-deferred-to-round-8). See [guaranteed recovery](design-decisions.md#recovery-through-player-actions-confirmed). |
| Confirmed | Ownership | [Capturable buildings and resource tiles](design-decisions.md#non-hq-income-sites-confirmed). Tiles start unclaimed. [Eligible holders](design-decisions.md#resource-tile-eligibility-confirmed) spend all remaining AP to [claim at End or timeout](design-decisions.md#resource-tile-claim-confirmed) and must stay continuously. |
| Confirmed | Resource tile income | [The holder pays on activation](design-decisions.md#resource-tile-payments-confirmed) starting on its next turn after claiming. Use normal speed and AP savings. All eligible group members pay before skip checks. |
| Confirmed | Opponent visibility | [Enemy claims require detection](design-decisions.md#resource-tile-visibility-confirmed). [Balances and transactions stay private](design-decisions.md#opponent-financial-privacy-confirmed). Inference from visible play is allowed. |
| Confirmed | Team resources | [Voluntary transfers](design-decisions.md#team-resource-transfers-confirmed) settle immediately for free during existing input windows, once per recipient per group. Promised gifts cannot guarantee recovery. [Teammate balances](design-decisions.md#teammate-financial-visibility-confirmed) visible during own input. Transfers count in neither resource total. |
| Confirmed | Upkeep | [No recurring unit or building upkeep for initial playtesting](design-decisions.md#upkeep-initial-playtest). [Revisit after testing](GAMEPLAY_CALLBACKS.md#standing-armies-without-upkeep). |
| Confirmed | Population | [Weighted supply starts at 24 per player and buildings can raise it to 200](design-decisions.md#supply-budget-initial-playtest). [Reserve at acceptance](design-decisions.md#supply-reservation-confirmed) and [keep through interruptions](design-decisions.md#supply-release-confirmed). [Supply persists through occupation](design-decisions.md#building-supply-confirmed). [Pause all deployments](design-decisions.md#over-cap-deployment-confirmed) while total usage exceeds capacity. See deployment and recovery below. |
| Deferred | Starting funds | [Set the amount with unit pricing in Round 8](design-decisions.md#starting-funds-deferred-to-round-8). Review setup controls in Round 9. |
| Confirmed | Configuration | [Common starting amount, standard income](design-decisions.md#economy-settings-initial-playtest) for initial playtesting. Set controls and allowed values in Round 9. |
| Confirmed | Production | [Full payment accompanies supply reservation](design-decisions.md#production-payment-confirmed). [Purchases are irreversible after acceptance](design-decisions.md#production-order-commitment-confirmed). [Buy on the producer’s own activation](design-decisions.md#production-purchase-timing-confirmed). [Spend 1 AP per order](design-decisions.md#production-purchase-ap-confirmed). [One active order and one prepaid waiting order](design-decisions.md#production-capacity-initial-playtest) per producer for testing. [Advance on deployment or removal](design-decisions.md#queue-advancement-confirmed). [Operational ticks to completion](design-decisions.md#production-duration-confirmed) in the independent event batch. |
| Confirmed | Deployment and recovery | [Deploy in the completion batch when eligible](design-decisions.md#automatic-deployment-confirmed). [Full first delay starts at deployment](design-decisions.md#newly-produced-units-confirmed), revising Round 2. [Retry next tick after a group clears a blocker](design-decisions.md#deployment-retries-after-groups-confirmed). [Evaluate after other independent changes](design-decisions.md#deployment-within-a-batch-confirmed). [Earliest finish, then seeded producer priority](design-decisions.md#contested-deployment-confirmed) for one exit. [Recovery includes legal cancellation and replacement](design-decisions.md#recovery-through-player-actions-confirmed). [Ignore the draw deadline when checking capability](design-decisions.md#recovery-and-the-tick-limit-confirmed). [Reassess actual contention after deployment](design-decisions.md#recovery-at-a-shared-exit-confirmed). |
| Confirmed | Voluntary cancellation | [Any undelivered order](design-decisions.md#voluntary-order-cancellation-confirmed) during own playable groups. [Prevents producer skips](design-decisions.md#cancellation-access-confirmed). [Free preview, immediate irreversible cancellation](design-decisions.md#cancellation-commitment-confirmed) for [0 AP](design-decisions.md#cancellation-ap-cost-confirmed). [Full refund at every stage](design-decisions.md#voluntary-refunds-confirmed). |
| Confirmed | Interrupted production | [Occupation freezes both orders](design-decisions.md#production-during-occupation-confirmed). [Work continues above cap](design-decisions.md#over-cap-deployment-confirmed). [Capture removes and fully refunds both orders](design-decisions.md#orders-on-capture-confirmed). [Destruction also refunds both](design-decisions.md#orders-on-destruction-confirmed). [Elimination discards outstanding commitments](design-decisions.md#orders-on-elimination-confirmed). [Surviving orders keep supply](design-decisions.md#supply-release-confirmed). The building’s activation countdown freezes during occupation. |
| Confirmed | Accounting | [Generated income only](design-decisions.md#resources-earned-confirmed) counts as earned. [Accepted purchase costs less refunds](design-decisions.md#resources-spent-confirmed) count as spent. Exclude transfers and unspent balances removed on elimination. |
| Confirmed | Balance | [Full payment at every eligible site](design-decisions.md#multiple-income-sites-initial-playtest). [No additional comeback bonus](design-decisions.md#comeback-assistance-initial-playtest) for initial testing. Check recovery after losing the last unit holding a resource tile. Compare [full payouts after waiting or skipping](GAMEPLAY_CALLBACKS.md#income-and-initiative) with income while spending AP. |

## Round 7 — Buildings and base development

| Status | Topic | Remaining decisions |
| --- | --- | --- |
| Partial | Activations | Building AP budgets including [1 AP per accepted order](design-decisions.md#production-purchase-ap-confirmed), cooldowns, other automatic activities and meaningful-action checks after [automatic income](design-decisions.md#automatic-income-confirmed). [Cancellation prevents producer skips](design-decisions.md#cancellation-access-confirmed). Income sources recover faster with saved AP. Set the discount and review sources with no optional actions. [Test income frequency](GAMEPLAY_CALLBACKS.md#income-and-initiative) against speed, waiting and skips. |
| Partial | Building roster | Review HQ and [capturable income buildings](design-decisions.md#non-hq-income-sites-confirmed), factories, barracks, airfields, naval yards, defenses and support buildings. Check urban landing facilities against the [provisional 25% parked aircraft cover](design-decisions.md#urban-cover-initial-playtest). |
| Open | Construction | Placement, builders, build time and terrain requirements. |
| Open | Base development | Upgrade trees, prerequisites, branches and specialization. |
| Partial | Combat | HQs cannot be destroyed. Defensive weapons, armor, health and targeting. |
| Partial | Occupation | Keep [owned building supply during occupation](design-decisions.md#building-supply-confirmed). [Freeze both production orders](design-decisions.md#production-during-occupation-confirmed). Review beach placement, occupation, ownership change with frozen ticks, entry and capture eligibility for neutral sites, former HQ functions including income, and the [empty queue on completed capture](design-decisions.md#orders-on-capture-confirmed). |
| Partial | Destruction | Apply [production refunds](design-decisions.md#orders-on-destruction-confirmed). Review ruins, rebuilding, demolition and salvage. |
| Partial | Deployment | Apply [Round 6 completion timing](design-decisions.md#production-duration-confirmed). Choose among multiple legal exits, preserving [priority for unavoidable contention](design-decisions.md#contested-deployment-confirmed). Review spawn tiles, blocked exits, rally points and building-specific restrictions under [automatic deployment](design-decisions.md#automatic-deployment-confirmed). Distinguish an exit guaranteed to reopen from one requiring enemy withdrawal. |
| Partial | Passive effects | Assign [supply bonuses](design-decisions.md#supply-budget-initial-playtest) by building. Review repair zones, radar, defensive bonuses and area effects. |

## Round 8 — Unit roster and progression

Use the [initial AP estimates](design-decisions.md#initial-ap-assignments-for-playtesting) and [terrain movement table](design-decisions.md#ground-movement-classes-confirmed) when reviewing each unit.

| Status | Topic | Remaining decisions |
| --- | --- | --- |
| Partial | Roster | Confirm, add or remove proposed units and upgrade branches. |
| Open | Roles | Tactical purpose, strengths, weaknesses and counters. |
| Partial | Activation | Final AP, speed and base cooldowns. Compare [resource tile income](design-decisions.md#resource-tile-payments-confirmed) by unit speed and price, especially cheap fast holders. |
| Open | Movement | Movement class, allowance and domain restrictions. |
| Partial | Detection | Review sight, stealth, camouflage and radar. Show a sonar provider overview with AP, scan radius, coverage and ability to act after scanning. Start at [radius 4](design-decisions.md#sonar-radius-initial-playtest) and adjust by unit during review. |
| Open | Armor | Categories, resistance values and immunities. |
| Open | Damage | Weapon types and effectiveness against each armor type. |
| Open | Weapons | Damage, minimum and maximum range, area radius and targeting restrictions. Check range zero across layers, mixed damage rounding, direct area attacks if proposed, single-target indirect fire, splash and reaction eligibility. |
| Partial | Overwatch | Eligible units, enhanced effects from extra AP and exceptions for spotting by other units. |
| Open | Abilities | Review [electronic warfare](design-decisions.md#electronic-warfare-deferred-to-round-8) alongside detection. Costs, cooldowns, targeting, effects and counterplay. |
| Partial | Transport eligibility | Assign eligible lander passengers. Each uses [one slot](design-decisions.md#lander-passenger-slots-confirmed). Check minimum useful movement for costly beach steps and repair lists for beached, parked and embarked recipients. |
| Partial | Pricing and supply | Use Round 7 cooldowns to set [starting funds](design-decisions.md#starting-funds-deferred-to-round-8), [all source payouts](design-decisions.md#income-amounts-deferred-to-round-8), unit prices, production durations and [supply weights](design-decisions.md#supply-budget-initial-playtest). Recheck affordable openings and time to recovery. |
| Open | Experience | Veterancy, leveling, promotions and persistent bonuses. |
| Open | Upgrades | Effects on existing units, future production or individual units. |

### Proposed roster awaiting review

| Domain | Starting unit | Proposed upgrades |
| --- | --- | --- |
| Ground | Infantry | Machine Gunner, Rocket Man, Sniper |
| Ground | Tank | Battle Tank |
| Ground | Artillery | Howitzer |
| Ground | Anti-Air Machine Gunner | SAM |
| Ground | L2L Rockets | Long-range L2L Rockets |
| Sea | Gun Boat | Destroyer |
| Sea | Submarine | Missile Submarine |
| Sea | Battleship | Carrier |
| Sea | Cruiser | Battle Cruiser |
| Air | Fighter | Stealth Fighter |
| Air | Bomber | Strategic Bomber |
| Air | AWACS | Electronic Warfare Platform |

## Round 9 — Match configuration and multiplayer

| Status | Topic | Remaining decisions |
| --- | --- | --- |
| Partial | Players | Teams, colors and spectator slots within the confirmed eight-player scope. |
| Partial | Alliances | Shared vision, friendly passage and diplomacy. Apply [voluntary teammate transfers](design-decisions.md#team-resource-transfers-confirmed) and [financial visibility](design-decisions.md#teammate-financial-visibility-confirmed) to multiplayer. Review allied transport, repair, elimination and guaranteed production without voluntary help. |
| Partial | Match settings | Configure the optional tick limit without revealing hidden activations or [changing production capability](design-decisions.md#recovery-and-the-tick-limit-confirmed). Review [common starting funds](design-decisions.md#economy-settings-initial-playtest), allowed values, fog, timers, restrictions and victory settings. Preserve standard income rates and the playtest supply rules. |
| Mostly defined | Turn timers | [Expiry closes input](design-decisions.md#end-undo-and-the-turn-timer-confirmed). Finish accepted actions and reactions, then End once. Review disconnects, grace periods and exceptional pauses. |
| Mostly defined | Local multiplayer | Remaining shared-screen handoff and replay edge cases. |
| Partial | Online multiplayer | [Recheck current voters at resolution](design-decisions.md#voter-eligibility-at-resolution-confirmed). Review proposal lifetime, changing or withdrawing votes, private submission during another player's group, hidden turns, local handoffs, stalled untimed groups and no humans remaining. Cover hosting, joining, invitations, lobbies and matchmaking. |
| Open | Disconnections | Reconnection, AI replacement, forfeiture and host departure. |
| Open | Save and load | Mid-match saves, multiplayer saves and restoration. |
| Open | Spectators | Visibility restrictions, delayed viewing and observer controls. |
| Partial | Replays | [Post-match perspectives](design-decisions.md#post-match-replay-confirmed) confirmed. Review switching, timeline controls and storage. |

## Round 10 — Maps and map editor

| Status | Topic | Remaining decisions |
| --- | --- | --- |
| Partial | Dimensions | Minimum, maximum and standard sizes by player count. |
| Partial | Terrain editing | Brushes, elevation painting, selection and bulk operations within the one-land-type rule. |
| Open | Placement | Units, buildings, ownership and [resource tiles](design-decisions.md#non-hq-income-sites-confirmed). [Tiles start unclaimed](design-decisions.md#initial-resource-tile-control-confirmed) even under a starting unit. Review land and water placement, bridge surfaces, terrain eligibility and overlap with buildings under the one-land-type rule. |
| Open | Validation | Accessibility, legal placements, connectivity and starting positions. Test separated objectives, legal bridge approaches, water elevations and routes lost when the final transport dies. |
| Open | Generation | Procedural maps, symmetry and random seeds. |
| Open | Workflow | Undo, redo, copy, paste, testing and saving. |
| Open | Sharing | Import, export, custom maps and version compatibility. |
| Open | Objectives | Special objectives, scenarios and scripted events. |

## Round 11 — AI and single-player

| Status | Topic | Remaining decisions |
| --- | --- | --- |
| Open | Difficulty | Difficulty levels and any AI advantages. |
| Partial | Voting | Review AI-only surrender decisions, original AI teammates and negotiated draw votes. Preserve [replacement AI consent](design-decisions.md#replacement-ai-surrender-votes-confirmed). Test a match continuing entirely under AI control with the tick limit off. |
| Open | Personalities | Aggressive, defensive, economic and specialized strategies. |
| Partial | Knowledge | Fog restrictions, memory and last-seen information. |
| Open | Tactical AI | Movement, targeting, terrain, overwatch and scouting. |
| Open | Strategic AI | Production, resource management, objectives and upgrades. |
| Open | Performance | Decision time, simulation budgets and large maps. |
| Open | Modes | Skirmish, campaign, challenges and tutorials. |

## Round 12 — Presentation and user experience

| Status | Topic | Remaining decisions |
| --- | --- | --- |
| Mostly defined | Initiative timeline | Large groups, scrolling, selection behavior and animation. Preserve [accurate visible schedules](design-decisions.md#inference-from-visible-initiative-confirmed) at normal refreshes without explaining hidden AP expenditure. |
| Partial | Camera | Projection, rotation, zoom, panning and automatic tracking. |
| Partial | Unit interaction | Selection, inspection, contextual actions, shortcuts and cancellation. |
| Partial | Combat previews | Damage breakdown, armor, cover and targeting overlays. |
| Partial | Map overlays | Movement, vision, attack range, elevation and threats. |
| Partial | HUD | [Private finances](design-decisions.md#opponent-financial-privacy-confirmed), [claim visibility](design-decisions.md#resource-tile-visibility-confirmed), objectives, minimap, notifications and player information. [Elimination notices](design-decisions.md#elimination-announcements-confirmed) identify only the player while play continues. Preserve fog in live views and playback. |
| Partial | Animation | Movement speed, attack timing, destruction, skipping and playback controls. |
| Open | Audio | Music, environmental sound, combat effects and alerts. |
| Open | Accessibility | Colorblind support, UI scaling, reduced motion and alternative controls. |
| Open | Menus | Main menu, settings, lobby, save selection and pause behavior. |

## Round 13 — Technical architecture and implementation planning

| Status | Topic | Remaining decisions |
| --- | --- | --- |
| Partial | Technology | Confirm Rust and Bevy versions and target platforms. |
| Open | Structure | Workspace organization, crates, modules and dependencies. |
| Partial | Simulation | Deterministic scheduling, command validation, undo and event processing. Check accepted [teammate transfers](design-decisions.md#transfer-commitment-confirmed) settle exactly once across retries and timeout. Define conservative proof of permanent separation and no winning path using the final economy, building and roster rules. Test hidden assets and uncertain cases. |
| Open | Data | Configurable units, terrain, buildings, weapons and balance values. |
| Partial | Networking | Authoritative simulation, synchronization and hidden-information filtering. |
| Open | Persistence | Map, save, configuration and replay formats. |
| Partial | Asset pipeline | Blender integration, model loading, animations and materials. |
| Partial | Testing | Unit tests, simulation tests, multiplayer verification and regressions. |
| Open | Performance | Map size targets, unit counts at the 200 supply ceiling across eight players, rendering and simulation benchmarks. |
| Open | Release scope | Prototype, minimum playable version, early access and full release milestones. |

## Deliverables for review after clarification

1. **Game design document** covering the confirmed gameplay rules.
2. **Technical architecture document** describing systems, interfaces and data ownership.
3. **Staged implementation roadmap** with dependencies, milestones and acceptance criteria.
4. **Gameplay testing register** maintained in [GAMEPLAY_CALLBACKS.md](GAMEPLAY_CALLBACKS.md) with tradeoffs, tests and eventual findings.
