# Round 9 consistency audit

[Resume](../INDEX.md#resume) · [Round 9 decisions](../rounds/09.md) · [Prior audit](round-8-audit.md)

**Complete.** H1–H9 apply existing rules. H10–H18 decided. No open decisions. Written scenarios only. No playtest results.

## Decisions

| Finding | Question | Status |
| --- | --- | --- |
| Major H10 | With fog off, do opponents see cargo and aircraft aboard Carriers? [9.15](../rules/multiplayer.md#match-settings) shows all units, but [cargo](../rules/transport.md#cargo) and [F7](../rules/aircraft.md#carrier) hide them | **Decided:** [keep them hidden](../rules/multiplayer.md#match-settings). Showing them was declined |
| Minor H11 | With fog off, does an eliminated player without teammates keep watching? 9.15 shows everyone the board, but [9.13](../rules/multiplayer.md#spectators-and-eliminated-players) freezes their map | **Approved:** [keep watching](../rules/multiplayer.md#spectators-and-eliminated-players) the public board |
| Major H12 | Do disconnected players count in votes on idle turns, pauses, timer changes and joining? With the timer off, one missing voter blocks an [idle vote](../rules/multiplayer.md#idle-turns) and their own pause never comes, so play can stop forever | **Approved:** [only connected players](../rules/multiplayer.md#votes) vote on these. Draws and surrenders still need everyone |
| Major H13 | What happens when a player deliberately leaves a duel or free-for-all? Only [team departure](../rules/multiplayer.md#surrender) is covered | **Decided:** [counts as surrender](../rules/multiplayer.md#surrender), except during an agreed pause. AI takeover was declined |
| Major H14 | Can one player restart a [paused](../rules/multiplayer.md#agreed-pauses) or [saved](../rules/multiplayer.md#saves) match while others are away, handing them to AI? | **Decided:** [only after 24 hours](../rules/multiplayer.md#saves), with the missing player marked **Replaced by AI**. The result still counts for them, including in any [future rating](../rules/results.md#summary) |
| Major H15 | Does quitting a [local match](../rules/multiplayer.md#saves) mid-turn replay the turn, undoing shots and reveals? | **Approved:** no, [resume mid-turn](../rules/multiplayer.md#saves) with permanent actions kept |
| Minor H16 | What happens to a saved match nobody returns to? Eliminated players would never get a result | **Approved:** [ends after 30 days](../rules/multiplayer.md#saves), provisional. Remaining sides are undecided |
| Major H17 | Do [spectators](../rules/multiplayer.md#spectators-and-eliminated-players) see balances and orders? Builds take 8–32 ticks, so many outlast the 12-tick delay | **Approved:** [hidden until the match ends](../rules/multiplayer.md#spectators-and-eliminated-players) |
| Minor H18 | How long do pause and joining requests stay open? [9.28](../rules/multiplayer.md#votes) covers only draws, surrender and timer changes | **Approved:** [60 seconds](../rules/multiplayer.md#votes), provisional, with the same wait before asking again |

## Findings

- **Major H1** — [Result order](../rules/victory.md#result-order) had no place for 9.32. It now follows surrenders, so a last human surrender also ends the match, and precedes draws and stalemate.
- **Major H2** — 9.30 saved only after group commits, but [9.31](../rules/multiplayer.md#saves) can freeze mid-group. Reloading would cancel shots, which the [disconnect limits](../rules/multiplayer.md#disconnects) forbid. The freeze now keeps the group as it stands.
- **Minor H3** — [Votes](../rules/multiplayer.md#votes) spoke of removing a dissenter, but under 9.28 a refusal already closes the proposal. Only a voter who has not approved can be removed.
- **Major H4** — A player who left could [spectate](../rules/multiplayer.md#spectators-and-eliminated-players) the whole board, then reclaim their seat. Barred, since a returning player sees only what their position could see.
- **Major H5** — Hidden turns leaked through takeover notices, used pause time, save cues, unseen proposal expiry, the idle override countdown and the agreed pause screen. All now follow [Waiting and normal refreshes](../rules/visibility.md#forecast).
- **Minor H6** — Reconnecting during a [pause](../rules/multiplayer.md#disconnects) resumes the current group at once. Disconnect and idle clocks stop during an agreed pause.
- **Minor H7** — Players replaced by AI are not voters. An eliminated human with a surviving AI teammate can resume a [save](../rules/multiplayer.md#saves) when no surviving human player remains.
- **Minor H8** — With [fog off](../rules/multiplayer.md#match-settings), all tiles are visible for area fire and nothing causes a sighting. Radar would otherwise prompt for a useless scan every activation.
- **Minor H9** — Teammates see pending [claims](../rules/economy.md#claims) like other live actions. "Teammates online" meant online play, not connection. [Results](../rules/results.md#summary) mark late joiners. Removed an outdated Round 5 note.

## Trace results

| Check | Result |
| --- | --- |
| G1 Allied access | Consistent. Full Carrier slots and garrisoned exits block allies without counting as guaranteed clearance. HQ loss removes teammates' units aboard before their own survival check, so it can eliminate them too. Only HQ losers and surrendering teams can still own craft, so removals never chain further. An unloaded passenger can draw overwatch on the craft owner's turn. |
| G2 Sight and overwatch | H8–H11. Otherwise consistent. Radar and sonar contacts end with the scanner's group, so they never support an ally's shot. Overwatch uses its own detection with fog on or off. |
| G3 Teammate turns | H9. Otherwise consistent. A hidden enemy turn between two teammates returns to Waiting. Purchases stay private while watching. |
| G4 Hidden timing | H4, H5 and H17. The tick limit, proposal expiry and countdowns share one refresh. An idle vote reveals that some hidden turn is stalled, which 9.24 accepts. |
| G5 Disconnects and AI | H2, H6, H12 and H13. Otherwise consistent. Skipped groups never start a pause. Takeover keeps the time, AP and transfer allowances left. |
| G6 Joining, saves and host | H4, H7, H14–H16 and H18. A new player gets their own pause total and idle override, since both are per player. An eliminated or departed host changes nothing in play. |
| G7 Votes and results | H1, H3 and H7. Otherwise consistent. One surviving AI side wins normally. Two or more are undecided and all humans lose. A departed human who can still return keeps their side human, so the match freezes instead. |

Keep [P1–P9](../GAMEPLAY_CALLBACKS.md) for playtesting, and add [P10 leaving and P11 AI replacement](../playtesting/victory.md#disconnects). Preserve [D1](../rules/visibility.md#observation), [B2](../rules/victory.md#draws) and [B9](../rules/scheduling.md#groups). No existing values changed. Next, when requested, [Round 10](../rounds/10.md).
