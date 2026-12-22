# Round 13 consistency audit

[Resume](../INDEX.md#resume) · [Round 13 decisions](../rounds/13.md) · [Prior audit](round-12-audit.md)

**Complete.** N1–N4, N24, N27 and N28 decided. The rest are fixes from existing rules or were approved with the **Default** items. No open decisions. Written scenarios and small experiments only. No playtest results.

## Decisions

| Finding | Question | Status |
| --- | --- | --- |
| Major N1 | Where should the [sealed copy](../architecture/online.md#when-the-host-leaves) be kept? Every player receives a sealed update after each accepted command. On a hidden turn, anyone watching their own network traffic can count the hidden orders, which breaks [Waiting](../rules/visibility.md#forecast) and the hidden twin test | **Approved:** [the relay keeps the sealed copy and the players hold its key](../architecture/online.md#when-the-host-leaves). Revises 13.25 and the relay data in 13.23. Fixed-beat updates to players and accepting the hint were declined |
| Major N2 | What should the [exception and label](../architecture/online.md#who-runs-a-match) say? They name only the host and "hidden information". A host can also change results, votes and timers and read private notes. After a host change another player's computer holds everything. A player who runs the relay holds the key and a sealed copy, so they can open the match unseen | **Approved:** a [fuller label](../architecture/online.md#who-runs-a-match) that also covers changes and host changes, a named relay or server, and a wider [exception](../rules/multiplayer.md#disconnects). Extends 13.21. A shorter label and no change were declined |
| Major N3 | When do teammates see a [late deployment](../architecture/information.md#late-deployments)? M8 covers only the owner. A teammate shown the unit at once would learn that hidden ticks passed | **Approved:** each teammate sees it at [their own next refresh](../rules/visibility.md#forecast), or just before an event that needs it. Extends M8. The owner's refresh and at once were declined |
| Major N4 | How long is match data kept? [H16](../rules/multiplayer.md#saves) opens results and replays to everyone when a save expires after 30 days, but the relay deletes the key on that day | **Approved:** keep it until [30 days after the match ends](../architecture/online.md#identity-and-privacy), at most 60 days in all for an unresumed match. Revises 13.23. Seven days and deleting at 30 days were declined |
| Minor N27 | Which **Default** items need changes? | Approved for playtesting: online and saves (13.24, 13.25 reconnecting, 13.26–13.32), simulation and hidden information (13.5–13.20), AI, ending checks and random maps (13.33–13.39), tests, targets and stages (13.47–13.48), tools, data files, client and store (13.2–13.4, 13.40–13.46, 13.52). None changed further |
| Minor N28 | Which [README suggestions](../architecture/delivery.md#readme-conflicts) should be made? | **Approved:** all 17, one of them corrected, and an 18th. The [README](../../README.md) is updated |

## Findings

**Online**

- **Major N5** — The old copy scheme could lose a match. Each group had a new key and the old one was deleted, so a drop between the two left a key and copies that did not fit. Players could also hold different updates. N1 removes this: the relay has one newest copy and replaces it only when the next is complete.
- **Major N6** — [Host change](../architecture/online.md#when-the-host-leaves) left gaps. The relay had to pick the next host but did not know who survives or who joined first. A host who lost the connection would have seen everyone else as disconnected and used up their pauses. Leaving during an agreed pause passed the whole match from player to player. Nothing said what a relay restart does. All now written.
- **Major N7** — A returning player got a view built from the present true state. It would show a deployment still held under M8, the real countdowns and moves not yet committed. It now starts from [what they were last shown](../architecture/information.md#views).
- **Major N8** — Replays could differ. Timer votes and [AI surrender offers](../rules/ai.md#votes-and-surrender) count only connected players, but connecting was not recorded. Example: a missing player's vote is not needed live, yet the replay waits for it. It is now a [match command](../architecture/simulation.md#what-is-recorded).
- **Major N17** — Saves were converted only from the previous release. Two updates within 30 days would strand a match that may still resume. Sealed updates from an older version were dropped, which could take back a shot against 9.30. See [versions](../architecture/storage.md#versions).
- **Minor N21** — iroh needs more than the plan said. Its [relays store nothing](https://docs.iroh.computer/concepts/relays), so copies, takeover order and codes are the game's own work, now in [stage 6b](../architecture/plan.md#stage-6b--online). Its default preset uses its makers' servers. It reported no loss within 60 seconds of a relay stopping, so the game needs its own check.

**Simulation and hidden information**

- **Major N9** — IDs counted across the match leak through [tie priority](../architecture/simulation.md#seeds), which uses them. A hidden enemy unit shifts later numbers and changed the order of two visible units in 647 of 1,000 test seeds. [Tick order](../rules/scheduling.md#tick-order) forbids this. IDs now come from their origin.
- **Major N10** — [Undo](../architecture/simulation.md#undo) kept everyone's memory. An opponent would keep a marker from a move that never happened, against [playback](../rules/visibility.md#playback). Only the mover's side now remembers. Undo also has to restore claims, occupation and building repairs, not only the actor and money.
- **Major N18** — [Rest's threat check](../architecture/information.md#previews-and-threats) did not say when the comparison is stored for a resting actor. Stored at the commit, an enemy revealed by a grouped ally counts as already known and never wakes it. It is stored at the opening. It also ignores weapons that cannot hit the actor, so the claim that it equals the threat map was wrong.
- **Minor N22** — Stalemate condition 3 now says a unit that **is at or can reach** a building, a teammate's included. Otherwise an occupier that cannot move could be missed.
- **Minor N23** — Half refunds need even construction prices. The loader now refuses odd ones.
- **Minor N24** — The [20% comparison](../rules/maps.md#validation) never said 20% of what. **Approved:** of the larger value.

**AI and speed**

- **Major N12** — A fixed step count did not limit time. A step was one action or one map search, and a whole-map search took over 100 times as long as a short one in the test. A step is now [one tile, line or action](../architecture/ai.md#work-budget).
- **Major N13** — Planning was said not to hold up a turn. The AI's next group is often a tick or two later in the same gap, so the wait includes it. Plans refreshed every 12 ticks were also too slow for a [capture warning](../rules/buildings.md#capture). Both changed.
- **Major N14** — Other targets broke the 1-second wait. A result check of 5 ms after each of 300 groups takes 1.5 seconds, and a full save at 7.5 ms takes over 2. Checks now need [0.1 ms](../architecture/delivery.md#performance-targets) in the common case, hidden groups are [saved together](../architecture/storage.md#saves), and Rest's comparison is skipped for AI seats.
- **Minor N20** — 270 and 1,000 activations are low. They assume average units. An army of mostly cheap units gives about 600 and 2,200.

**Structure and stages**

- **Major N11** — The [crates](../architecture/platform.md#workspace) could not compile. AI and network name commands, but those were in `sim`, which they may not use. Command types move to `rules`.
- **Major N15** — [Stages](../architecture/plan.md) needed later ones. 6a and 5b tested maps built only in 6c, which itself needs 6a. 6b tested AI takeover without needing 6a, and spectators and AI-only matches use the replay screen from 6d. Stage 4 tested sound from 6d, and stage 1 tested Rest M1 and M2 and production. All moved.
- **Major N16** — Many **Playtest** items had no stage: match settings and one-device lobby, minimap, alerts, log, tick limit, map notes, menu pause, Continue, late joining, eliminated players' views, AI speed, remapping, friend-or-foe colors and most editor tools of README 4 and 5. All added.
- **Minor N19** — The [clock table](../architecture/online.md#clocks) left out contact pauses, AI playback, the idle override and the resume countdown, and said some clocks never stop although a host change stops all. Dates now come from the relay, since a player could change their own computer's.
- **Minor N25** — The [game design draft](../GAME_DESIGN.md) left sightings and overwatch out of what blocks undo.
- **Minor N26** — Two [README suggestions](../architecture/delivery.md#readme-conflicts) needed work. The exit test of milestone 1 includes production, which comes in milestone 5, so an 18th is added. The one for starting buildings named milestone 2 and asked for a Barracks and Factory before anything can be produced.

**Rule changes** Every edit to `docs/rules` before this audit was a link, 13.13 or 13.21. None changed another meaning. This audit adds N2 to [multiplayer](../rules/multiplayer.md#disconnects), N3 to [fog](../rules/visibility.md#forecast) and N24 to [maps](../rules/maps.md#validation).

## Trace results

| Check | Result |
| --- | --- |
| K1 Host drops mid-move | Consistent after N1 and N5. A move resolves at once on the host, so it either reached the relay or nobody saw it. The mover's game sends it again, with the same result. |
| K2 Host drops mid-group or between groups | N6. The group, its undo list and time left come from the last record, up to 5 seconds old. |
| K3 Host returns, new host drops | Consistent after N5. The counter bars the old copy. The first host is again first in line and takes over from the relay's copy. |
| K4 One player left, or one returns after 24 hours | Consistent. That player hosts, and AI fills empty places once pauses run out or the 24-hour rule allows. They could then read everything, as the label says. |
| K5 Relay restarts | N6 and N21. |
| K6 Getting the copy early | The key alone opens nothing. Knocking the host offline gives the copy only to the next in line. A player running the relay can open it at any time. Both covered by N2, not prevented. |
| K7 What a host can see or change | N2. Everything, including votes, notes, AI plans and spectators. |
| K8 Late deployments | N3 and N7. Two held at once and saves are now written out. |
| K9 Undo, sole spotting, hidden results | N10. Otherwise consistent. A lock never consults a hidden result. |
| K10 Layers and replay | N8 and N19. Otherwise Rest, signals, votes, expiry, menu pause and playback sit in the right layer. |
| K11 Rest and threat map | N18. |
| K12 Update during a saved match | N17. Replays play as stored. |
| K13 Recovery claim | Holds. No difference from a full search in 60,000 random small positions. |
| K14 Stalemate conditions | Hold by argument after N22. No sequence without one of the three ends any player. Not tested by search. |
| K15 Exact numbers | Hold after N23. Movement fits quarter points, and repairs, half sight and sight lines need only whole numbers or fractions. The 2-of-3 AP example is right, and floating point gives 11. |
| K16 AI budget | N12–N14 and N20. Filtering for eight players is a small part, about 0.03 ms per activation in the test. |
| K17 Crates and stages | N11, N15 and N16. |

## Outside facts

Checked on 2026-12-22 against official pages.

| Claim | Result |
| --- | --- |
| Bevy 0.20.1 on 2026-10-28, needs Rust 1.97.1, breaking changes about every 3 months, "deterministically, but arbitrarily" | Confirmed |
| Rust 1.100.1 newest stable | Confirmed. The release notes already list 1.101 for 2026-12-24 |
| iroh 1.7.0, direct routes can be switched off, relay cannot read traffic | Confirmed. Relay-only traffic tested on one computer only |
| DigitalOcean $4–12, Hetzner from €5.49, Steam $100 | Confirmed. Hetzner excludes tax. A domain name for an encrypted web address is extra |
| Blender 5.3, model counts, 2,212 build files | Confirmed from the files |
| $6 machine is enough, 1 megabit a second, model limits, 480 units at 60 frames, AI times, replay size | Estimates or untested |

## Experiments

Throwaway programs in the scratchpad on a fast desktop. They show size and order, not results on the minimum computer.

- **Recovery** 60,000 random positions of 1–3 producers, quick test against full search. Leaves out time and contested exits.
- **Numbers** 16,740 delays against exact fractions. Floating point was wrong in 152. Also ID ties and activation counts from the roster.
- **Speed** Short move search 0.0006–0.0008 ms, whole 96 × 96 map 0.39 ms, 10-tile sight 0.004 ms, threat map for 100 enemies 0.5 ms. Simplified rules and no AI choice.
- **Saving** 7.5 ms for a full save, 6 ms for a small added record.
- **Relay** iroh 1.7.0 with its own test relay and direct routes off. Both sides reported only the relay path and published no other address. Does not prove play between homes, load or restart.

Keep P1–P20 for playtesting. Preserve [D1](../rules/visibility.md#observation), [B2](../rules/victory.md#draws) and [B9](../rules/scheduling.md#groups). Shades for orange, yellow, pink and black stay open. Next, when requested, [stage 0](../architecture/plan.md#stage-0--setup) and the pending removal of the Raptor build files.
