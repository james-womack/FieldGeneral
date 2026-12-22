# Simulation

[Index](../INDEX.md) · [R13](../rounds/13.md) · [Scheduling](../rules/scheduling.md) · [Undo and commitment](../rules/commitment.md) · [Movement](../rules/movement.md) · [Combat](../rules/combat.md) · [Economy](../rules/economy.md) · [Deployment](../rules/deployment.md) · [Activation](../rules/activation.md) · [Supply](../rules/supply.md)

The [`sim` crate](platform.md#workspace) holds the only true match state. All items are **Default** unless marked.

## State

**13.5** One plain data structure holds everything that can change a result.

- Board, units, buildings, orders, balances, supply, schedule, open group, proposals, [Rest](../rules/scheduling.md#rest) settings and the match seed.
- Each side's **knowledge**: current sight, [last seen map](../rules/visibility.md#observation), markers and sighting history. It belongs in the simulation because [opening checks](../rules/scheduling.md#groups), [sighting locks](../rules/movement.md#sightings) and Rest depend on it.
- The exact map and balance values the match started with.
- Every unit, building, order, action and group gets an ID that is never reused, including after destruction. Build it from where the thing came from, such as a map tile at the start, or a producer and its own order count. Never use one counter for the whole match. A hidden unit would shift every later number and with it the [tie priority](#seeds) of visible actors, which [tick order](../rules/scheduling.md#tick-order) forbids outside its one group exception (**[N9](../reviews/round-13-audit.md#findings)**). An order keeps its ID through [promotion and retries](../rules/production.md#interruption). True IDs never leave the host, because their numbering would reveal hidden production. See [viewer handles](information.md#views).

## Commands and events

**13.6** People, AI and the network all submit the same commands through one check. Each carries the player, group ID and a running number, so a late, repeated or foreign command is rejected without effect.

- The check has two parts. **Apparent legality** uses only what the player knows, and is all that a rejection may mention. **Resolution** uses the true board. A hidden obstacle is never a rejection. The command is accepted and ends in [contact](../rules/movement.md#contact-and-fallback) or another rule's result.
- A move sends its whole route. The simulation follows that route and never searches for another.
- One command resolves completely, with every reaction, before the next. [Sighting](../rules/movement.md#sightings) and [overwatch](../rules/overwatch.md#reaction) pauses are only shown and timed. They decide nothing, so they never stop the simulation halfway.

**13.7** Resolution produces ordered events, such as step entered, shot fired or order paid. Each records its tick, true actors and, **at that moment**, which sides could see each part. Later code never works out past sight again. Events are the only source for screens, sound, logs, results, AI memory and replays.

## Ticks

**13.8** A match runs as one loop with no clock.

1. Jump to the earliest due tick.
2. Resolve the [independent batch](../rules/scheduling.md#tick-order), then [deployments](../rules/deployment.md#batch), then one result check.
3. Form the first [group](../rules/scheduling.md#groups). Restore budgets, expire old overwatch, lift reboarding waits and credit payments, then run opening checks, and close it at once if every member skips or [rests](../rules/scheduling.md#rest).
4. Otherwise wait for commands until the group closes.
5. Commit the group, run the [result check](../rules/victory.md#result-order) and form the next group on this tick. When none remain, return to step 1.

Sort every list by a stated key before use: tick, speed, seeded priority, then ID. Batch results never depend on the order in which items are found.

## Seeds

**13.9** The host draws the [match seed](../rules/scheduling.md#tick-order), one [seed per AI seat](../rules/ai.md#seeds-and-replays) and the [random starts](../rules/maps.md#seats) separately from the operating system. A [map seed](../rules/maps.md#random-maps) is public and also separate, so none reveals another.

- **Tie priority** is a BLAKE3 hash keyed by the match seed over scheduled tick and actor ID, compared as a number. [Overwatch ties](../rules/overwatch.md#reaction) use the current tick. [Exit contention](../rules/deployment.md#contention) uses the batch tick and producer ID. Adding another actor cannot change any existing value.
- AI and the map generator use ChaCha8 with the game's own code for picking from a range, since library helpers can change between versions.
- The simulation draws nothing else at random.

## Numbers

**13.10** Whole numbers only. No floating point in `rules`, `sim`, `maps` or `ai`.

| Value | Stored as |
| --- | --- |
| [Movement points](../rules/terrain.md#ground) | Quarter points, so 0.5 is 2, 0.75 is 3 and 1.5 is 6 |
| Ticks, health, money, supply, AP, speed | Whole units |
| Percentages and [maximum discount](../rules/scheduling.md#delay) | A pair of whole numbers, such as 1/3 |
| Half sight, half refunds | Half sight [rounds down](../rules/naval.md#detection), minimum 1. Refunds need [even construction prices](../rules/buildings.md#construction) |
| [Damage](../rules/combat.md#damage) before rounding | One fraction, multiplied through every step and rounded once |
| [Sight line heights](../rules/lines.md#obstruction) | Compared by multiplying both sides, never by dividing |

With maximum discount `n/d`, `p` AP saved of `P`, base cooldown `C` and speed `S`:

    delay  = max(1, ceil(100 × C × (d×P − n×p) ÷ (S × d × P)))
    damage = max(1, floor((2×top + bottom) ÷ (2×bottom)))   for any positive damage top/bottom

- **Why it matters** A throwaway test compared these with 64-bit floating point over 2,718 delays. Eight came out one tick too long. One is in the roster: a [Heavy Lander or Missile Submarine](../rules/roster.md#movement-and-tempo) with speed 80 that saves 2 of 3 AP waits exactly 10 ticks, but floating point gives 11.
- The longest chain of [damage modifiers](../rules/combat.md#damage-types) tested stayed far inside 64 bits. Use 128-bit intermediate values anyway, and stop on overflow in every build.
- A balance value that does not fit these units, such as a movement cost of 0.6 or an odd construction price, is refused when [data loads](content.md#data-files).

## Repeatable results

**13.11** The same start and commands give the same state on every computer.

| Risk | Safeguard |
| --- | --- |
| Bevy system order | No Bevy in the [simulation](platform.md#boundaries) |
| Hash map order | Ordered maps and indexed lists only. Hash maps are banned by an automatic check |
| Floating point | Banned by an automatic check |
| Threads | The simulation uses one. [AI](ai.md#work-budget) may use more, combining results in a fixed order |
| Clock, frame rate, language settings | Not reachable from these crates |
| Windows and Linux differences | [Tests](delivery.md#tests) compare a fingerprint of the state after every command on both |

## What is recorded

**13.12** Three layers. The host fixes the order of everything in the first two when it arrives.

| Layer | Contains | Kept in |
| --- | --- | --- |
| **Match commands**, change the simulation | Every order, undo and End. [Rest](../rules/scheduling.md#rest) set or lifted. [Signals](../rules/ai.md#teamwork), answers and destination marks. [Votes](../rules/multiplayer.md#votes) on draws, surrender, [AI offers](../rules/ai.md#votes-and-surrender) and timer changes. Leaving. **Group closed** by timer expiry or an [idle vote](../rules/multiplayer.md#idle-turns). AI takeover, return and [late joining](../rules/multiplayer.md#joining). **Connected** and **disconnected**, since [some votes](../rules/multiplayer.md#votes) count only connected players (**[N8](../reviews/round-13-audit.md#findings)**) | Saves and replays |
| **Session records**, change clocks or access but never the board | Clock values, used disconnect time, [agreed pauses](../rules/multiplayer.md#agreed-pauses), idle override used, votes to pause or join, playback time left, [map notes](../rules/screens.md#waiting-and-handoff), what each player has been shown | Saves only |
| **On the device only** | Camera, selection, viewing speed, skip, sound, settings and **Avoid overwatch**, which only affects the route sent | Settings |

- **Timer expiry** The session watches the clock and inserts one **Group closed** command between commands. A replay repeats that command and needs no clock.
- **Continue** during a pause, the [menu pause](../rules/screens.md#menus-and-lobby) and the [20-second playback limit](../rules/presentation.md#playback) only stop or start clocks. They leave no command.
- **Rest** set outside the owner's turn takes effect in host order, before or after the next group opens, never during its opening check.
- Private notes stay with the owner's seat in the save and are left out of replays.

## Undo

**13.13** A reversible action changes only its own actor, its owner's pending money and what the actor did to its tile or building, such as a claim, an [occupation](../rules/buildings.md#occupation) or an Engineer's [building repair](../rules/health.md#repairs). Store the exact values it replaced and put them back on undo.

- Each accepted action also lists what it needed, using known facts only: positions, passage, vacant slots, sight, AP, money and participants.
- To undo, check every later standing action against the board without this one. If any need fails or its cost or known effect changes, undo is refused with that [known reason](../rules/interface.md#orders). An action already sighted, fired on or permanent is refused at once.
- Hidden hits and losses are never consulted, so they cannot change a button or reason.
- **Decided** The [last seen map](../rules/visibility.md#observation) keeps what was seen. Undo restores position, state, movement and AP, never the memory of the player who moved and their team. Opponents' knowledge does go back, since an undone move [leaves no trace](../rules/visibility.md#playback) for them (**[N10](../reviews/round-13-audit.md#findings)**).

## Commitment and locks

**13.14** Accepting a permanent action also locks everything it needed, directly or through other actions. Unrelated actions stay reversible.

At End, timer expiry or an idle vote, in this order:

1. Refuse new input. Anything already accepted has fully resolved.
2. Commit remaining actions, then pending stances, claims, jobs and captures if still valid.
3. Apply [occupation](../rules/buildings.md#occupation), releases, ownership and supply.
4. Set each member's delay from its own AP left.
5. Run one [result check](../rules/victory.md#result-order).

## Payments exactly once

**13.15** Money moves only through one ledger inside the simulation. Each entry has a cause ID: this group's payment for this source, this order's price or refund, or this transfer.

- A cause ID can be used once. A retry, repeated message, reload or timeout finds the existing entry and does nothing.
- A [transfer](../rules/economy.md#transfers) debits, credits and uses its allowance as one command. No state exists with only half of it.
- The ledger feeds [results](../rules/results.md#totals), and tests check its balance formula after every command.
