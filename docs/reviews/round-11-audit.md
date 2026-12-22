# Round 11 consistency audit

[Resume](../INDEX.md#resume) · [Round 11 decisions](../rounds/11.md) · [Prior audit](round-10-audit.md)

**Complete.** L1–L2 decided. L3–L16 apply existing rules or correct provisional play standards. No open decisions. Written scenarios only. No playtest results.

## Decisions

| Finding | Question | Status |
| --- | --- | --- |
| Major L1 | May AI use undo to check empty routes for free? [11.1](../rules/ai.md#fairness) gives it a human's commands, but it could check dozens of routes in under a second | **Approved:** [AI never undoes](../rules/ai.md#fairness). Narrows 11.1. Limited undo and full undo were declined |
| Major L2 | Should a replacement AI alone on its side accept a draw? [11.34](../rules/ai.md#votes-and-surrender) bars it from offering surrender because the player may return | **Decided:** [keep 11.32](../rules/ai.md#votes-and-surrender), so it accepts unless it believes it is winning. Accepting only when losing, and never accepting, were declined. [P11](../playtesting/victory.md#disconnects) tracks the effect |

## Findings

- **Major L3** — The [fixed wait](../rules/ai.md#pace) applies only with AI, so its sudden start gave away a takeover that [H5](../rules/multiplayer.md#disconnects) hides until a normal refresh. It now starts, and stops, only after every opponent has been shown the change.
- **Minor L4** — 11.7 said every hidden AI turn fits in 1 second. That fails online when another human can see the turn play out. The longer [wait](../rules/ai.md#pace) is the same [hint](../rules/visibility.md#forecast) a human's turn gives. Speed and skip never shorten the wait.
- **Major L5** — Scaled pauses contradicted the fixed [sighting](../rules/movement.md#sightings), [contact](../rules/movement.md#contact-and-fallback) and [overwatch](../rules/overwatch.md#reaction) lengths. They scale only on AI turns. An AI's own sighting pause would have told opponents it had seen something. Matches that begin without AI also had no [speed](../rules/ai.md#pace) for a later takeover, and one player's online skip could have rushed everyone.
- **Major L6** — [Decisions](../rules/ai.md#seeds-and-replays) must not depend on real time, but timers, signals and votes do. The AI now reads signals at fixed points, an expiry is recorded like any command, playback never uses up its timer, and votes are answered at a result check. Every seat gets its AI seed at match start.
- **Major L7** — [Surrender offers](../rules/ai.md#votes-and-surrender) had no audience, lifetime or limit per side, and [9.29](../rules/multiplayer.md#votes) keeps surrender proposals within the team. Only the opposing humans who vote see an offer. It follows 9.28, and an AI team shares one offer and one wait.
- **Major L8** — [Hopeless](../rules/ai.md#votes-and-surrender) could apply to a side about to capture an enemy HQ. It now also requires that no win is in reach.
- **Major L9** — [Takeover and return](../rules/ai.md#takeover) did not cover passengers, marks or signals. Marks could be set only when boarding, so passengers on a replaced player's craft had none.
- **Minor L10** — AI units do not board human craft, yet an AI could ask a human for a [pickup](../rules/ai.md#teamwork). It now asks only AI teammates. Carrier landings stay allowed.
- **Major L11** — [HQ defense](../rules/ai.md#strategy) needed knowledge that fog hides, and expected raids and army mix went beyond the [guesses](../rules/ai.md#memory-and-scouting) of Beginner and Easy. All now follow 11.9. Scouting looks for an enemy HQ's defenses, since [10.6](../rules/maps.md#knowledge-at-match-start) already shows every HQ.
- **Major L12** — Beginner plans only the current turn, but [11.37](../rules/ai.md#maps-and-test-play) needs every AI to cross water, and captures and construction take two turns. [Every level](../rules/ai.md#difficulty) now carries through such work.
- **Minor L13** — The HQ-only [opening](../rules/ai.md#strategy) kept the Engineer safe while needing it to build the Barracks. It now builds near the HQ, and an island start may need a naval yard or Airfield first. The [submarine](../rules/ai.md#tactics) advice now says to counter enemy submarines with sonar.
- **Minor L14** — [11.31](../rules/ai.md#teamwork) barred AI aircraft from ever using a teammate's Airfield, which [9.5](../rules/multiplayer.md#allied-access) allows. Repair stops are now an exception.
- **Minor L15** — [AI-only matches](../rules/ai.md#maps-and-test-play) let the watcher see everything, but a Random personality stays hidden from everyone until the results. Resuming needs no Ready screen. [Skirmish](../rules/ai.md#single-player) no longer requires a human.
- **Minor L16** — [Lessons](../rules/ai.md#single-player) never taught movement or terrain, and 9.37 would have saved them. Movement and terrain added, no saves.

## Trace results

| Check | Result |
| --- | --- |
| K1 Fairness and privacy | L1, L5 and L11. Otherwise consistent. Shared sight, markers, previews and contact match a human's. With fog off, hidden loads stay hidden from AI too. |
| K2 Difficulty and personalities | L11 and L12. Otherwise consistent. No level or personality changes money, AP or information. |
| K3 Seeds and saves | L6. Otherwise consistent. Match, map and AI seeds stay separate. A group frozen or quit midway resumes with its accepted actions, and replays never ask the AI again. |
| K4 Pace and Waiting | L3–L5. Otherwise consistent. Countdowns still refresh only when a visible activation begins, never when the wait ends. |
| K5 Teamwork | L9, L10 and L14. Otherwise consistent. Transfers keep their limits and timing. A gift must arrive before the check, since [recovery](../rules/victory.md#recovery) never counts a promise. |
| K6 Votes and surrender | L2 and L6–L8. Otherwise consistent. An accepted offer resolves with other surrenders, after normal victory and before draws. Two sides remain, so it always ends the match. |
| K7 Takeover and return | L1–L3 and L9. Otherwise consistent. Time, AP, orders and transfer allowances carry over. A seat with a possible returning human never offers surrender. |
| K8 AI-only matches | L15. Otherwise consistent. Result order skips only the check for matches without human sides. The last AI side wins normally, stalemate still draws, and the 30-day expiry covers online saves only. |
| K9 Openings and maps | L12 and L13. Otherwise consistent. A Barracks costs 200, within Low starting money of 400. From 0 money, two HQ payments of 150 cover it. Engineers are foot units, so an HQ-only island start can still capture. |
| K10 Single-player | L15 and L16. Otherwise consistent. A lone human's elimination ends a skirmish when two or more AI sides survive. Challenges that need only normal victory do not wait for 10.30. |

Keep [P1–P15](../GAMEPLAY_CALLBACKS.md) for playtesting, with [P2](../playtesting/initiative.md), [P11](../playtesting/victory.md#disconnects) and [P14](../playtesting/ai.md#tradeoffs) extended. Preserve [D1](../rules/visibility.md#observation), [B2](../rules/victory.md#draws) and [B9](../rules/scheduling.md#groups). No existing values changed. Next, when requested, [Round 12](../rounds/12.md).
