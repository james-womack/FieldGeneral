# Combined audit of Rounds 4 and 5

[Index](../INDEX.md) · [R4](../rounds/04.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md)

Complete against Rounds 1–3 by written review and worked scenarios only. No open decisions. Original severity and resolution references follow. Current rules incorporate the decisions.

| Severity | Decision | Resolution |
| --- | --- | --- |
| Critical | A1 | [Permanent executed attacks](../rules/activation.md#actions) |
| Critical | A2 revision | [Permanent separation added alongside all-skip stalemate](../rules/victory.md#draws), later extended by [B2](round-6-audit.md#1-zero-unit-recovery) |
| Critical | A3 | [Simultaneous surrenders](../rules/multiplayer.md#surrender) |
| Major | A4–A6 | [Selective undo](../rules/commitment.md#dependencies), [simultaneous starts and skips](../rules/scheduling.md#groups), [timeout](../rules/commitment.md#deadline) |
| Major | A7a–c | [Event batches](../rules/scheduling.md#tick-order), [release at zero](../rules/buildings.md#occupation), [result order](../rules/victory.md#result-order) |
| Major | A8–A11 | [Voter recheck](../rules/multiplayer.md#votes), [elimination notices](../rules/victory.md#result-order), [initiative inference](../rules/visibility.md#forecast), [capture through neutralization](../rules/buildings.md#capture) |
| Major | A12a–b | [Fallback and blocked transitions](../rules/movement.md#contact-and-fallback) |
| Major | A13a–c | [Declared landing](../rules/aircraft.md#landing), [dive and surface reactions](../rules/naval.md#navigation), [transition alerts](../rules/movement.md#sightings) |
| Major | A14–A15 | [Bridge surfaces](../rules/terrain.md#bridges), [ground-only suspension](../rules/buildings.md#occupation), [provisional urban parking cover](../rules/terrain.md#ground) |
| Minor | A16a–c | [Casualties, takeover row and outcomes by side](../rules/results.md) |
| Minor | A17 | Documentation corrected only. Separate playable outcomes from synthetic ties, use later terrain and naval decisions and distinguish provisional numbers from completed reviews |

## Worked checks and follow-up

Capture, result timing, boarding, visibility and arithmetic checks were resolved. One group has one controller and a completing capturer survives commitment. Multiple enemy HQs can fall to it. Opposing simultaneous captures or a lone successful capturer losing for zero units at that check are synthetic cases. [Keep tie fallback](../rules/victory.md#elimination).

- **P1** — [Pickup timing incentive](../playtesting/domains.md#passengers), including visible group splits and repeated skips.
- **P2** — [Empty-route scouting](../playtesting/initiative.md), [indirect area fire and repairs prolonging play](../playtesting/combat.md), [defender count vs expected damage](../playtesting/movement.md). Preserve fog while evaluating permissible inference.
