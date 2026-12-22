# Occupation, victory and multiplayer

[Testing register](../GAMEPLAY_CALLBACKS.md) · [Index](../INDEX.md)

## Building defense

**P7** Track [unarmed buildings](../rules/buildings.md#facilities) under early raids, defended approaches and consecutive captures. Compare HQ loss and time to intervene against the two-step capture window. Revisit building weapons if captures prove too easy.

## [Occupation and capture](../rules/buildings.md)

| Concern | Compare or observe |
| --- | --- |
| Suspension | Cross, stop briefly, stay through End or timeout, then leave, undo or destroy occupier. Compare ground unit vs parked aircraft and beached lander where permitted. Verify exact delay, private undo and separate exit blockage. Track denial without capture. |
| Due release | Occupy before due action. Release at zero between faster and slower remaining actors. Repeat on final tick, undo, destruction and HQ elimination. Check ordering after results and no duplicate activation. Compare capture at frozen zero with full delay, immediate sight and capacity but no payment. |
| Foot capture | Replace tank on HQ with foot unit. Compare response before vs after second activation, spare movement detour vs stationary capture. Track scouting and exposure. Remove foot units and production on disconnected fronts, check cross-gap attacks. |
| Progress | Compare replacement, repair, survival at 1 HP, departure and return vs valid or sighting-locked undo. Attack, wait or time out on second turn. Check resets, ongoing occupation and stacked defense. |
| Commitment | Switch with pending capture, try using future sight, undo vs End and timeout. Board or kill capturer before commitment. Compare hidden HQ and factory warnings across owner, third party and replay. No early transfer or targeting. |

## [Victory](../rules/victory.md)

| Concern | Compare or observe |
| --- | --- |
| Recovery | Compare HQ capture against surviving army vs occupation. Lose last unit with funded cooldown, guaranteed income, irrelevant event or the [HQ](../rules/buildings.md#facilities) as sole producer crossed, occupied or vacated. Repeat with a separate Factory, which matters only while the HQ is occupied or sealed (**[J1](../reviews/round-10-audit.md#findings)**). Compare undo, End and timeout. Test stranded tank and hidden submarine. Measure searching, stalling and denial. |
| Elimination notice | Blindly sink last hidden craft empty vs loaded without recovery, then leave hidden survivor. Compare attacker, third party and local playback. Check identity-only announcement and unchanged markers and countdowns. |
| Ties | Blast destroys both last units without recovery → draw. Separately compare lethal friendly splash on pending HQ capturer vs survival at 1 HP. Track sacrificial draws. **Synthetic only** simultaneous normal claims with one completed HQ capture give capturer priority. |
| Third parties | Raid HQ while army faces rival. Bombard defenders without destroying HQ. With the HQ occupied or sealed, compare third-party factory denial with concurrent HQ loss releasing factory before production check vs surviving occupier. Check hidden release and stored delay. Reverse action order. |
| Neutralization | Finish uninterrupted partial capture after owner eliminated vs timeout, departure or replacement. Compare already transferred building, former vs original HQ, no redistribution and no survivors vs uninvolved survivor. Measure spoils and incentives to hide or spend early. |
| Teams | Eliminate one member with only allied funding vs guaranteed own production. Check bridge release and neutral factory race. Measure waiting and solo comeback. Test simultaneous last-member loss without decisive capture vs earlier capture by eliminated ally. |

## [Allied access](../rules/multiplayer.md#allied-access)

| Concern | Compare or observe |
| --- | --- |
| Shared sight | Compare long-range units firing on allied spotting vs own scouts, 2v2 vs larger teams. Track AWACS and Radar dominance. Verify overwatch never fires on allied detection alone. |
| Blocking | Garrison an ally's Airfield, producer and only exit, then leave late. Track blocked landings, late deliveries and avoidable eliminations. |
| Dependence | Fill an ally's Carrier or lander, then sink it or eliminate its owner. Leave passengers aboard while the owner delays or an AI takes over. Track stranded units and swings. |
| Live turns | Watch an ally move and undo beside a hidden enemy turn. Check neutral Waiting, logs, private purchases, coaching and time spent. |

## [Disconnects](../rules/multiplayer.md#disconnects)

| Concern | Compare or observe |
| --- | --- |
| Abuse | Drop repeatedly, just before expiry, mid-animation, on a hidden turn and right after AI takeover. Check the total pause, frozen timer, committed actions, neutral Waiting and no extra information. Track extra thinking time and whether 2 minutes suits real outages. |
| Idle votes | With the timer off, vote out a slow thinker, an absent player and a hidden turn. Compare first and later votes. Track pressure on slow players and stalling with occasional input. |
| **P10** Leaving | Compare [leaving as surrender](../rules/multiplayer.md#surrender) with closing the game to get AI takeover instead. Track how often players dodge surrender, accidental losses and leaving during an agreed pause. Revisit if closing the game becomes the usual way out. |
| **P11** Replaced by AI | Compare results where the AI wins or loses after [takeover](../rules/results.md#summary). Check whether a [Normal, Balanced replacement](../rules/ai.md#takeover) (**11.35**) suits both weak and strong players and leaves a returning player a position they recognize. Check that the mark is clear and that counting the result as if the player had played on feels fair to both sides. Track [draws](../rules/ai.md#votes-and-surrender) a replacement accepts in even matches and opponents who ask right after a drop (**[L2](../reviews/round-11-audit.md#decisions)**). Revisit before adding any rating. |
| **P20** Trust in player hosting | Compare [player-hosted](../architecture/online.md#who-runs-a-match) and Dedicated Server matches (**13.21**). Ask whether players notice and understand the label, suspect the host or avoid hosting. Track [host changes](../architecture/online.md#when-the-host-leaves), their length, lost actions and what the **Reconnecting** screen gives away. |
| Stopping | Compare agreed stops with the [24-hour wait](../rules/multiplayer.md#saves), one player staying away and the 30-day end. Track blocked matches. |
| Fog off | Hide loads in transports and Carriers with [fog off](../rules/multiplayer.md#match-settings). Check whether players expect to see them and whether remaining Waiting screens confuse. |

## [Draws](../rules/victory.md#draws) and [surrender](../rules/multiplayer.md)

| Concern | Compare or observe |
| --- | --- |
| Match length | Compare [Short, Medium and Long limits](../rules/multiplayer.md#match-settings) with matches played without one, by map size and player count. Track ticks to a decision, draws at the limit and stalling near it. |
| Stalling | Occupy or seal both HQs, since either could otherwise [train Engineers](../rules/buildings.md#facilities) and rebuild. Compare permanent island separation and refusal to draw with hidden transport, cross-gap weapon or future recovery. Remove last route. Repeat patrol with hidden progress. Compare adjacent helpless forces cycling futile orders against one reachable win via cancellation, joint funding or a later deployment. Check B2 even without a tick limit. Check false draws and timing leaks. Test decisive last tick, next tick, jump past limit and viable late delivery protecting until limit. |
| Proposals | Compare 24-tick [draw and surrender proposals](../rules/multiplayer.md#votes) with longer ones in slow and fast armies. Track missed votes on shared screens, repeated requests and inferred holdouts. |
| Order | Vote after elimination, then submit late approval with decisive capture pending vs undone. Combine surrender, unanimous draw and permanent separation on final tick. Check reasons, End vs timeout and delays with timer off. |
| Votes | Concede while blocking third parties, reverse initiative. Remove a voter who has not approved, withdraw approval, replace approver or eliminate after surrender. Check private feedback, no vote inheritance and [AI votes](../rules/ai.md#votes-and-surrender) that follow human teammates. |
| AI | Leave with partial AP and hidden unit. Compare divided vs unanimous human surrender votes. Let last humans leave without surrender. Track position continuity, fog, incentives and remaining AI-only match length. |
| Batch | Reverse all concessions in duel, teams and free-for-all at End, timeout and limit. Capture Red HQ then all remaining sides surrender vs only one. Verify no earlier HQ priority in zero-survivor draw. |

## [Results](../rules/results.md)

| Concern | Compare or observe |
| --- | --- |
| Privacy | Eliminate early then sink hidden loaded craft by enemy or friendly fire. Compare administrative removal and destruction just before elimination. Check losses, kill credit, full totals and viewpoint switching only after match. Monitor marker leaks and rematch knowledge. |
| Outcomes | Compare low-kill HQ winner vs higher kills, early attacker vs hiding, eliminated teammate victory and AI takeover. Verify one marked row, no score or rankings. Earlier HQ loser loses while later simultaneous conceders draw. Compare same-check losses. |
