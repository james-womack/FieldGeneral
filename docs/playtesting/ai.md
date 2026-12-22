# AI and single-player

[Testing register](../GAMEPLAY_CALLBACKS.md) · [Index](../INDEX.md) · [AI rules](../rules/ai.md)

## Tradeoffs

**P13 Strength without advantages** Play every [level](../rules/ai.md#difficulty) with new and experienced players. Track win rates, whether neighboring levels feel different, whether weak moves look foolish and whether Hard still challenges experts. Revisit a labeled bonus level only if Hard stays too easy.

**P14 Fixed wait** Compare the 1-second [Waiting](../rules/ai.md#pace) screen with shorter and longer ones, for two and eight players. Track total time added per round, how often AI overruns its [budget](../architecture/ai.md#work-budget), including long gaps while a player's actors [rest](../rules/scheduling.md#rest) and whether players can still tell when a hidden AI acted, including when another human watches the AI's turn or AI takes over mid-match.

**P15 Surrender offers** Compare [offers](../rules/ai.md#votes-and-surrender) with playing on. Track cleanup time saved, offers made too early or too late, how often players refuse and what the offer reveals under fog. Read together with [P12](maps.md#hq-engineers).

## [AI rules](../rules/ai.md)

| Concern | Compare or observe |
| --- | --- |
| Fair information | Change only hidden units, orders or seeds and compare AI [decisions](../rules/ai.md#fairness). Ask players when they suspected cheating, especially against Hard [guesses](../rules/ai.md#memory-and-scouting). |
| Personalities | Hide each [personality](../rules/ai.md#personalities) and ask players to name it afterward. Compare win rates, since none should be plainly stronger. |
| Free-for-all | Track who AI players [attack](../rules/ai.md#strategy) and whether they gather on one human by accident. |
| AI teammates | Track [signals](../rules/ai.md#teamwork) sent, followed and refused, money received, stranded passengers, including after takeover and return, and blocked exits. Check whether a team with AI gains a steady extra income. |
| AI votes | Ask for [draws](../rules/ai.md#votes-and-surrender) while ahead, even and behind. Track whether players use the answer to learn hidden information. |
| Speed | Compare [speeds](../rules/ai.md#pace) with several AI players. Track missed events and time between a human's turns. |
| Maps | Run AI in every seat on the [first maps](../rules/maps.md#first-playtest-maps), random, **Uneven** and island maps. Track stalls, AI that never crosses water, Beginner and Easy on islands, and matches without a tick limit that do not end. |
| Lessons | Compare new players with and without the [lessons](../rules/ai.md#single-player). Track time, steps where they get stuck and mistakes about turn order in their first skirmish. |
