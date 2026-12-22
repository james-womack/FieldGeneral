# AI architecture

[Index](../INDEX.md) · [R13](../rounds/13.md) · [AI rules](../rules/ai.md) · [Observations](information.md#ai-observations) · [AI tests](../playtesting/ai.md)

All items are **Default** and numbers are **provisional**.

## Algorithm

**13.34** Scored goals and a limited search over the AI's own moves. No machine learning, so behavior can be explained and tuned.

1. **Remember** Update known positions from shown events, with the time each was last seen, and [guesses](#memory-and-saved-state) if the level allows.
2. **Plan** Score goals such as capture, defend, claim, scout, build, repair and attack for each part of the map. Assign units and money to the best ones. Plans continue until finished, impossible or clearly worse than another, so multi-turn work is [carried through](../rules/ai.md#difficulty).
3. **Choose** At its group, list sensible actions for each member. Try short sequences for the whole group on a copy of its **known** board and keep the best few at every step.
4. **Act** Send one command, take in what it revealed, then return to step 3.

All scores are whole numbers. The [AI seed](../rules/ai.md#seeds-and-replays) only chooses between plans within a small score margin. The remaining tie goes to a fixed order.

- Openings, supply, recovery and HQ defense are goals in step 2. Urgent ones, such as [recovery](../rules/victory.md#recovery) or a [capture warning](../rules/buildings.md#capture), come before the rest.
- Votes, [surrender offers](../rules/ai.md#votes-and-surrender) and signal answers are small separate decisions from the same memory.

## Levels and personalities

**13.35** Levels change how much is considered. Personalities change goal weights only.

| Level | Plan | Sequences kept | Replies considered |
| --- | --- | ---: | --- |
| Beginner | Current turn, plus finishing work begun | 1 | None |
| Easy | One turn, small groups | 2 | None |
| Normal | About three turns, mixed groups | 6 | Threat map only |
| Hard | About five turns, whole army and team | 12 | Best known enemy reply |

Goal weights and these settings live in a [data file](content.md#data-files).

## Work budget

**13.36** Count work in steps, never time. One step is one tile visited, line checked or action scored, so every step costs about the same. An earlier draft counted a whole map search as one step, although it can cost over 100 times a short one (**[N12](../reviews/round-13-audit.md#findings)**). Each member of a group gets a fixed number of steps for its level, and unused steps are not saved. The number never depends on players or match size, so [difficulty never drops](../rules/ai.md#maps-and-test-play). It is set by the worst normal match below.

**Splitting the work** Goal planning is the slow part. It can run beside play but still counts toward the wait, since an AI's next group often comes a tick or two later in the same gap (**[N13](../reviews/round-13-audit.md#findings)**).

- Refresh plans when the AI's group closes, at most once per 12 ticks, from what it knew at that moment. Use the result from its first group at least 4 ticks later (**provisional**).
- Urgent events, such as a [capture warning](../rules/buildings.md#capture) or [recovery](../rules/victory.md#recovery), are scored in step 3 of the next group and never wait for a plan.
- Run it beside play and wait for it if it is not ready. Since its input and first use are fixed, computer speed cannot change a decision.
- Plans for different AI seats can run on separate threads. Groups themselves run in order, since each may change the next.

**The 1-second wait** One gap can hold many hidden groups, since fast actors act several times. Targets on the [minimum computer](delivery.md#performance-targets):

| Case, eight players with one person | AI activations in one gap | Target |
| --- | ---: | --- |
| Normal: 100 supply each, 12 ticks | About 300 to 600 | Under 1 second in 99 of 100 gaps |
| Stress: 200 supply each, 24 ticks | About 1,100 to 2,200 | Measured, under 3 seconds |

- Plan for 500 activations, so 2 ms each at most for everything. Aim for 1 ms of AI choice, 0.2 ms of simulation, filtering and result check, and 0.3 seconds for all plans in the gap together. Keep the rest spare.
- Counts are estimates (**[N20](../reviews/round-13-audit.md#findings)**). The low end uses average [supply](../rules/roster.md#prices-supply-and-build-time) per unit, the high end an army of mostly cheap units. Both include about 14 to 22 buildings per player. An army of only Infantry would pass 800.
- A throwaway test on a fast desktop took about 0.002 ms for one unit's reachable tiles, 0.003 ms for a 10-tile sight check and 0.17 ms to search a whole 96 × 96 map. A slower computer may take several times longer. This suggests that the target is reachable but does not prove it.
- If the [benchmark](delivery.md#performance-targets) misses, reduce steps for that level everywhere. Never reduce them during a match.
- A [turn timer](../rules/ai.md#seeds-and-replays) that runs out ends the group through the normal [recorded close](simulation.md#what-is-recorded). Steps are far smaller than the shortest preset, so expect it only on a very slow computer.
- [Rest](../rules/scheduling.md#rest) can lengthen gaps for a person to 24 ticks. Track this under **[P14](../playtesting/ai.md#tradeoffs)**.

## Memory and saved state

**13.37** Memory belongs to the seat and is built only from its shown events.

- Keep each enemy's last seen type, health, place and the turn in the AI's own count. Normal spreads it over tiles it could have reached. Hard also lists what known enemy buildings could have produced. Both use the [shared threat and movement calculations](information.md#previews-and-threats) and public rules.
- The session also keeps this sighting history for human seats, so a [takeover AI](../rules/ai.md#takeover) starts from what that seat has seen. It gets none of the player's private notes.
- [Saves](storage.md#saves) hold the seed, number of draws used, memory, plans and any plan being worked out, stored as its input. After loading, that plan is worked out again to the same result.
- After an update with different AI, a saved match keeps its memory and makes new plans.
