# Gameplay callbacks

Use this list after playtesting to revisit decisions where two goals compete. The [design decisions](design-decisions.md) hold the current rules. These tests are proposals. No playtest results have been recorded yet.

When a new conflict comes up, add or update an entry with the chosen rule, what it costs and a scenario that could change the decision. After testing, record the build, observations and whether to keep or revise the rule. Update the design notes when a change is approved.

## Standing movement review

Revisit **all movement rules after playtesting**, including existing and future decisions. Record movement changes here or in a focused callback. Compare each class on open ground, roads, rough terrain, climbs and mixed routes. Include forced stops, repeated moves, AP recovery and route selection. Track arrival times, unexpected stops and whether players can predict reachable tiles. Use the focused tests below to investigate differences before revising any rule.

## Hidden enemies and speed priority

**Current rule.** A hidden enemy between two friendly units on the same tick waits for the [friendly group to finish](design-decisions.md#hidden-enemies-within-a-group-confirmed). This preserves switching, undo and fog privacy. Concealment can cost the enemy its chance to act before a slower unit.

**Test.** Replay tick 8 with F1 at speed 150, E1 at 125 and F2 at 100. With E1 visible, expect F1 → E1 → F2. With E1 hidden, let F2 go first and switch freely before End. Compare the controls with E1 absent. Try revealing E1 during F1's move and record whether players understand the order. Watch for an incentive to avoid scouting so F2 can act earlier.

## Countdown privacy and timing accuracy

**Current rule.** [Countdowns freeze](design-decisions.md#countdown-privacy-under-fog-confirmed) during hidden turns. The [neutral Waiting indicator](design-decisions.md#online-waiting-indicator-confirmed) conceals who is acting. Players may still infer activity from a long wait or mistake the frozen value for a live reading.

**Test.** Compare visible ticks 6 and 12 with and without a hidden human turn at tick 9. Reopen the tooltip during a 40-second wait. Repeat with two consecutive hidden actors and check that the indicator never flickers or restarts. Ask whether players understand the jump from 6 to 0 and whether elapsed waiting time alone gives away the hidden turn.

## Shared-screen handoffs and fog

**Current rule.** The [local handoff screen](design-decisions.md#shared-screen-multiplayer-confirmed) names the next player while hiding the board until Ready. It protects private views but reveals who acts and can slow frequent handoffs.

**Test.** Pass control to a player whose only acting unit is hidden. Check that the outgoing tooltip and selection vanish before the name appears, the incoming view stays private and no turn time is lost before Ready. Try watching, skipping and automatically bypassing an empty replay. Verify the same starting time budget in all three cases. Record what players infer from repeated handoffs and how much replay time adds to a match.

## Player handoffs and timeline length

**Current rule.** [Timeline groups](design-decisions.md#same-tick-groups-and-player-choice-confirmed) split at every change of player or tick. This makes handoffs clear but can produce many small groups in an eight-player match.

**Test.** Show two Red units followed by one Green unit on the same tick, then alternate owners across a crowded timeline. Ask players who acts next and check how far ahead they can see without scrolling.

## Automatic skips in a group

**Current rule.** [All members start together](design-decisions.md#group-activation-start-confirmed). One check per unit keeps timing predictable but can cost a unit a move that becomes possible seconds later.

**Test.** At tick 8 give a unit with normal delay 12 no action except moving to its only reachable stop, occupied by a grouped ally. Verify an owner-only skip and a retry at 14 even if the ally moves away. Repeat with an apparently clear stop containing a hidden enemy. Expect no skip and normal contact on entry attempt. Give the boxed unit an available capture action instead and check that it can act. Try a fully skipped group and verify automatic closure with one recovery per unit.

## Overwatch and uninterrupted movement

**Current rule.** Selected units can spend AP on [deliberate overwatch](design-decisions.md#deliberate-overwatch-confirmed). The automatic reaction rewards defensive preparation, but a moving player may expect a clear route to complete uninterrupted.

**Test.** Move through the same lane with overwatch inactive, active and visible, then active and concealed. Ask players when they expected fire, whether they understood why it occurred and whether they expected undo to remain available. Compare short and long attack animations with their corresponding 7–10 second pauses. Check whether the player can identify the shooter and damage taken before movement resumes, and whether repeated pauses slow the match too much.

## Overwatch and the value of extra AP

**Current rule.** [Entering overwatch](design-decisions.md#deliberate-overwatch-confirmed) spends all remaining AP, with at least 1 required. If the effect is identical at every cost, units may gain an advantage by moving first even when they already occupy a good defensive position.

**Test.** Compare committing 1, 2 and 3 AP against the same enemy approach. Record how often players spend AP on unnecessary moves before choosing overwatch. Use the results when considering stronger effects for specific units.

## Coverage previews and fog

**Current rule.** The [overwatch overlay](design-decisions.md#deliberate-overwatch-confirmed) uses only the observer's visible information. Actual fire can differ from the preview if visibility or targeting conditions change.

**Test.** Arm overwatch, switch units and undo. Verify the owner recovers the AP and the opponent never sees a temporary icon. Repeat with End and timeout, then inspect the same visible defender with and without a concealed blocker. Compare the highlighted tiles and check that no hidden position is disclosed. Ask whether players expect a guaranteed shot on every highlighted tile. Send a target through attack range beyond the defender’s sight while a scout tracks it. Check whether players understand why standard overwatch holds fire and compare with any indirect-fire exceptions approved during roster review.

## Overwatch duration and speed

**Current rule.** An unused [overwatch shot](design-decisions.md#deliberate-overwatch-confirmed) expires at the start of the defender's next activation. Faster defenders act more often but cover fewer ticks per AP commitment.

**Test.** In separate runs, arm defenders with delays of 6 and 12 ticks. Have an enemy cross the lane 8 ticks later. Compare how often the faster defender has to renew the stance and whether players can anticipate when coverage ends.

## Overlapping overwatch and speed priority

**Current rule.** [Defenders fire in speed order](design-decisions.md#deliberate-overwatch-confirmed). A faster defender may spend its only shot on a weak target while a slower defender stays concealed and ready.

**Test.** Send a weak unit, then a valuable unit through overlapping coverage. Swap defender speeds and repeat. Compare a first-shot kill with a three-shot sequence. Check that the extra four seconds make it clear which attack caused each change in health. Check whether players can predict who fires, which shots remain and whether sending a decoy reliably neutralizes the strongest defender.

## Sighting alerts and movement control

**Current rule.** Each [new sighting step](design-decisions.md#spotting-enemies-during-movement-confirmed) pauses movement and the clock for five seconds, locks undo and automatically resumes a clear route. Players can see what happened but cannot stop short of a newly exposed threat.

**Test.** Reveal two enemies together on step two and another on step four. Compare those ten seconds of pauses with one five-second pause for all three on the same step. Ask whether players noticed each threat, expected to be able to stop or found the delays excessive.

**Transition sightings.** [Consistent alerts](design-decisions.md#sightings-during-transitions-confirmed) can prolong a busy landing. Reveal two enemies on takeoff before the first step. Expect one five-second pause and a locked move. Repeat with one interception and expect only its 7–10 seconds. Test touchdown, unloading, diving and surfacing with newly visible targets. Verify no extra reaction from a sighting and no duplicate alert for the same enemy in one move.

## Contact and concealment

**Current rule.** [Direct contact](design-decisions.md#hidden-blockers-confirmed) reveals even a concealed blocker, costs 1 AP and locks undo. Players understand why movement failed, but probing a tile can identify an enemy that normal vision would miss.

**Test.** Use a blocker that remains concealed until contact. Ordinary forest concealment ends at orthogonal adjacency, so it cannot by itself produce this case. Compare a 1 AP unit with a 3 AP unit that can reroute. Watch whether probing becomes a routine substitute for scouting and whether players understand the transition to a last-seen marker.

## Independent undo and scouting

**Current rule.** [Independent moves](design-decisions.md#action-rollback-and-sighting-alerts-confirmed) can be undone in either order. A sighting locks a move, but learning that a route is empty can also be valuable.

**Test.** Have F1 explore an empty route, move F2 elsewhere and undo F1. Watch for repeated risk-free searches. Then move F2 onto F1's starting tile and ask players to predict which moves they can undo.

## Private movement and delayed playback

**Current rule.** [Opponents see movement when it becomes permanent](design-decisions.md#opponent-visibility-of-movement-confirmed). This protects tentative plans but can make independent moves appear in a different order or reveal when a move became locked.

**Test.** Move F1, move F2 and attack with F2. Compare ending the group with undoing F1 first. Check that the observer sees F2 move before its attack, never sees an undone path and cannot see parts of a route that were hidden at movement time. Ask whether the playback order was understandable.

## Shared deadline and final moves

**Current rule.** [One turn timer](design-decisions.md#end-undo-and-the-turn-timer-confirmed) covers actions and undo. Timeout applies End with normal recovery. A late move can leave almost no time to correct a mistake.

**Test.** Finish a two-unit group at 30 seconds and again at 85 seconds on a 90-second clock. Compare missed undos and time spent waiting for handoff. Check whether players understand why the clock keeps running after the last AP is spent.

**Action underway at zero.** Finishing an accepted action prevents the timer from cutting a route short but extends playback. Start a move with one second left toward a factory beyond overwatch. Compare surviving, dying and encountering a blocker with the same moves completed before manual End. Expect identical positions, occupation, recovery for survivors and one victory check per group. Verify normal pauses, no input at zero, no late capture and no execution of an unsubmitted preview.

## AP recovery and attack frequency

**Current rule.** Saving AP shortens cooldown even when an attack ends the activation. That rewards restraint while giving high-AP units more frequent stationary attacks.

**Test.** Reproduce the [72-tick comparison](design-decisions.md#attack-frequency-check) with 6, 8 and 9 attacks for 1, 2 and 3 AP respectively. Repeat with movement before attacks where possible. Check whether the extra attacks make stationary play too attractive or overwhelm lower-AP units.

## Corner visibility and cover

**Current rule.** [Sight through a corner](design-decisions.md#sight-across-corners-confirmed) stays open beside one opaque tile and closes between two. One obstacle gives [partial cover against direct fire](design-decisions.md#direct-fire-across-corners-confirmed) even though the target remains visible.

**Test.** Place a scout and target diagonally adjacent within sight range. Add one opaque neighbor and then a second. Reverse the viewing direction and ask players to predict each result before showing the vision overlay. Compare the attack previews for a clear shot, a penalized shot and a blocked shot. Repeat the same attack with two different cover types while keeping the units and armor unchanged. Check that players can identify which tile grants cover and predict the damage difference.

## Forest visibility and concealed occupants

**Current rule.** A ground observer can see through one forest tile but [detects occupants](design-decisions.md#forest-concealment-confirmed) only from an adjacent side. This allows an ambush even when the terrain behind the defender is visible.

**Test.** Put a concealed enemy in the forest and a visible enemy on plains behind it. Approach from a diagonal and then from an adjacent side. Check whether players understand when the closer enemy appears and why its last-seen marker can remain after retreat.

## Road speed and exposure

**Current rule.** [Roads](design-decisions.md#roads-confirmed-properties) replace the terrain they cross and provide no cover. With 6 movement points, wheeled units can travel 12 road tiles or 4 plains tiles. Tracked units can travel 8 or 6 respectively.

**Test.** Offer a direct route across plains and a longer road through a forest. Compare route choices with and without enemy overwatch on the road. Check whether the threefold increase in wheeled travel distance makes roads too dominant or enables unexpected opening attacks.

## Forest sight and damage through trees

**Current rule.** Ground sight ends at the second forest tile, while [direct damage](design-decisions.md#fire-through-forests-confirmed) halves per intervening forest. The target’s own forest reduces remaining damage by 25% for both fire types.

**Test.** Compare otherwise legal shots through zero, one and two forest tiles. At two intervening tiles, use a friendly scout to spot the target. Check that ordinary direct fire becomes available, standard overwatch holds fire and losing the scout’s vision removes the shot. Move the target from plains into forest and compare direct and indirect damage previews. Check whether players can distinguish losing sight from losing damage and whether repeated reductions make longer shots ineffective.

## Terrain names and elevation

**Current rule.** [Hill and mountain terrain](design-decisions.md#hills-mountains-and-elevation-confirmed) describe surface conditions independently of elevation. A mountain tile can be lower than a neighboring road.

**Test.** Place a high road beside a low mountain. Ask players which tile is higher and which surface affects movement. Paint a road over the mountain, save and reload, and check that the height stays unchanged. Watch for confusion between rocky ground and elevation.

## Urban cover and infantry defense

**Current rule.** [Urban cover](design-decisions.md#urban-cover-initial-playtest) halves direct and indirect damage for foot units and reduces both by 25% for vehicles. All three classes pay 1 movement point per tile.

**Test.** Attack the same infantry unit on plains, in forest and in a city block. Repeat with vehicles. Compare how many attacks it takes to clear each position and whether attackers still have practical ways to dislodge infantry from urban objectives.

## High ground and scouting

**Current rule.** [Downhill sight](design-decisions.md#downhill-sight-range-confirmed) gains one tile per level without a separate cap. [Uphill sight](design-decisions.md#uphill-sight-range-confirmed) loses one tile per level down to a minimum of 1. A single lookout can cover long approaches while remaining difficult to spot from below.

**Test.** Place a sight-4 observer at +3 overlooking open ground at −3. Verify that targets at distances 10 and 11 are respectively visible and hidden. Reverse the view with another sight-4 observer at −3 and verify that its uphill range is 1. Compare scouting routes with and without the lookout. Check whether holding one high tile makes other scouts unnecessary.

## Ridge protection against explosions

**Current rule.** [Ridges halve splash damage](design-decisions.md#ridge-protection-from-splash-damage-confirmed) once per distinct ridge before cover, even though indirect weapons can fire over them. A unit behind a ridge can still take damage.

**Test.** Place identical targets at equal distances from impact, one behind a ridge and one in the open. Compare damage previews, then move the impact across the ridge. Compare a broad ridge with two narrow ridges separated by a valley. Check whether players can predict which side is protected and how many reductions apply.

## Full damage across a blast

**Current rule.** [Blast damage](design-decisions.md#blast-damage-by-distance-confirmed) has no distance falloff. A target on the outer ring takes the same base damage as a target at the center. A larger radius can greatly increase total damage against grouped units, including [friendly units and buildings](design-decisions.md#friendly-fire-from-blasts-confirmed).

**Test.** Compare identical groups in tight and dispersed formations against radius-1 and radius-2 blasts. Check whether aiming at empty ground between units consistently outperforms targeting an occupied tile when both are legal. Place a friendly unit on the outer ring and check whether players notice the warning and anticipate full damage.

## Blast feedback under fog

**Current rule.** [Concealed targets](design-decisions.md#concealed-blast-targets-confirmed) take damage without confirming a hit to the attacker. This protects hidden positions but can make a successful attack look ineffective.

**Test.** Compare identical blasts on an empty forest, a hidden survivor and a hidden unit destroyed on impact. Compare the attacker’s sounds, animations, logs and markers. Verify the defender receives the correct result in each case. Repeat with a concealed indirect shooter. Check that neither a projectile trail nor a camera pan exposes its firing position. Compare with the [temporary reveal during direct fire](design-decisions.md#concealed-attackers-confirmed) and verify normal visibility resumes afterward.

**Attack commitment.** [Every executed attack is permanent](design-decisions.md#attack-commitment-confirmed). This closes a way to probe for concealed hits but makes mistaken shots costly. With a 2 AP attacker and another ally still able to act, cancel a preview, then fire in each forest trial. Expect no preview cost, 1 AP retained for recovery, the attacker finished and no attack undo. Switch units and repeat with End and timeout. Check for identical controls and a single cooldown. Track how often players try to retract a mistaken shot.

**Dependent moves.** [Selective locks](design-decisions.md#undo-dependencies-confirmed) preserve independent plans but can surprise players switching units. Move a scout so an otherwise unseen empty tile becomes visible, move infantry out of the blast, then fire. Try undoing the scout, the infantry and an unrelated tank. Only the tank should remain reversible. Repeat with independent vision already available and no other dependency on the scout. The scout should now be reversible too. Compare against a concealed casualty and check that undo choices and explanations match.

## Friendly passage and forced stops

**Current rule.** [Friendly passage](design-decisions.md#passing-through-friendly-ground-units-confirmed) keeps narrow routes usable, but a forced stop cannot leave two ground units on the same tile.

**Test.** Route a unit through two friendly units toward an apparently empty destination. Repeat with a hidden blocker at the destination. Check that the preview stays identical and that the player understands the final position and remaining movement budget.

**Cross-domain fallback.** [The correction itself](design-decisions.md#forced-stops-after-passage-confirmed) avoids a second exposure but can leave a scout safe at its origin. From A pass a friendly submerged unit at B and contact a hidden submarine at C. Expect a return to A with 1 AP and 1.5 movement points spent. Repeat with surface ships and an occupied flight endpoint where hidden occupancy is possible. Verify outward reactions stand, no return-path sightings or shots occur and undo stays locked.

## Occupation and temporary stops

**Current rule.** [Occupation begins at End or timeout](design-decisions.md#start-of-occupation-confirmed). This preserves undo, but players may expect a factory to shut down as soon as a tank stops there.

**Test.** Cross the factory, stop and leave in two moves, then stay through End. Repeat with timeout. Check that only staying suspends the factory and ask when players expected its countdown to freeze.

## Undoing a withdrawal

**Current rule.** [Departure permits normal undo](design-decisions.md#undoing-departure-confirmed). Players can reconsider a withdrawal, but a temporary change in building status could expose private movement.

**Test.** Leave a factory with 3 ticks frozen, switch units and undo. Check that it remains suspended with 3 ticks left and the owner sees no withdrawal. Repeat with a sighting that locks the move and verify the countdown resumes with 3 ticks left.

**Due at occupation.** Preserving zero can put a released factory ahead of waiting units. Occupy a speed-125 factory just before it acts at tick 10. Release it during a group at tick 18 with actors of speeds 150 and 100 still waiting. If play continues, expect 150, factory, 100 without interrupting the group. Repeat with an undone withdrawal, destruction of the occupier, HQ elimination of its owner and a final tick of 18. Check for premature disclosure, duplicate activations and mistaken extra delays.

## Slow units on costly terrain

**Current rule.** [One costly step](design-decisions.md#steps-exceeding-the-full-movement-allowance-confirmed) can consume a full movement allowance. This keeps routes accessible but can erase speed differences on difficult ground.

**Test.** Compare wheeled units with 3 and 5 points crossing successive uphill swamp tiles. Check whether players expect both to advance one tile per activation and whether faster units still benefit on mixed routes.

## Class minimums and unit variety

**Current rule.** [Class minimums](design-decisions.md#minimum-movement-by-class-confirmed) give each movement class a predictable baseline but limit how slowly specialists can move.

**Test.** Once values are set, compare the slowest units of each class on roads, in urban blocks and on a swamp approach. Check whether terrain costs and the costly-step exception preserve useful differences.

## Foot movement minimum

**Current rule.** The [2-point foot minimum](design-decisions.md#foot-movement-minimum-initial-playtest) allows two plains tiles but only one forest tile. A slow foot unit can cross a mountain tile just as quickly as a forest tile because of the costly-step exception.

**Test.** Revisit after playtesting. Compare 2 and 3 points on separate six-tile stretches of level plains, forest and mountain. Expect 3, 6 and 6 activations at 2 points versus 2, 3 and 6 at 3 points when moving each activation. Record whether slow foot units arrive in time to contest objectives and whether forest feels too restrictive.

## Wheeled movement minimum

**Current rule.** The [3-point minimum](design-decisions.md#wheeled-movement-minimum-initial-playtest) matches slow foot units across plains but triples their reach on roads.

**Test.** Compare 2, 3 and 4 points on equal-length plains and road approaches. Record how often taking a longer road detour wins the race to an objective.

## Tracked movement minimum

**Current rule.** The [3-point minimum](design-decisions.md#tracked-movement-minimum-initial-playtest) favors tracked units over wheeled units on plains and reverses that advantage on roads at equal budgets.

**Test.** Race both classes across six plains tiles, six road tiles and a mixed route. Check whether the road advantage offsets slower wheeled travel across plains.

## Avoid overwatch and route cost

**Current rule.** The [Avoid overwatch toggle](design-decisions.md#avoid-overwatch-toggle-confirmed) lets players trade movement points for less visible exposure. A longer route can still encounter concealed defenders.

**Test.** Give a tracked unit 4 points on plains. Cover only the middle tile of a two-step route with visible overwatch. Toggle on to preview a four-step detour and off to restore the direct path. Add concealed overwatch along the detour and verify both previews stay unchanged. Check whether players expect guaranteed safety.

## Default route and movement savings

**Current rule.** Avoid overwatch starts on. This reduces accidental exposure but can leave too few movement points for a second move.

**Test.** Offer the four-step detour above to a player planning two moves. Check whether they notice the extra cost and find the toggle before committing.

## Remembering route preferences

**Current rule.** Each player’s toggle persists for the match. This saves repeated input but a player could forget they turned avoidance off.

**Test.** Turn it off for a tank, hand control to another player and return to infantry near visible overwatch. Check that the other player’s setting stayed on and that the original player notices their own setting before moving.

## Unavoidable overwatch

**Current rule.** [Minimizing distinct defenders](design-decisions.md#unavoidable-overwatch-confirmed) reflects one shot per stance but a single powerful defender can be more dangerous than two weaker ones.

**Test.** Compare a detour crossing one strong defender’s coverage twice with a cheaper route through two weak defenders. Check whether players understand the warning and why the detour wins. Compare their choices with the cost-only preview.

## Route length and turns

**Current rule.** [Route ties](design-decisions.md#route-ties-confirmed) favor fewer steps over fewer turns. Shorter paths can still zigzag.

**Test.** Compare equally ranked routes with a short zigzag and a longer straight-sided detour. Check which route players expect. Repeat with equal step counts and verify the route with fewer turns wins.

## Directional bias in tied routes

**Current rule.** The final tie uses fixed map directions. The same route survives camera rotation, but mirrored positions may favor different approaches.

**Test.** Preview an unobstructed northeast move, rotate the camera and verify north still comes first. Mirror the setup and compare how often players adjust the chosen path.

## Manual route controls

**Current rule.** [Waypoints and drawing](design-decisions.md#manual-route-editing-confirmed) support quick detours and precise paths but players must understand which steps the game calculates.

**Test.** Route through a narrow gap using a waypoint and then draw the same path. Compare editing time, mistakes and expected AP cost before committing.

## Manual choices and avoidance

**Current rule.** [Manual instructions](design-decisions.md#manual-routes-and-overwatch-confirmed) take priority over avoidance. Players may mistake an enabled toggle for protection on a drawn path.

**Test.** Draw through a visible firing lane, then toggle avoidance twice. Verify the path stays intact and the warning appears when enabled. Repeat with a waypoint in the lane and check that automatic sections avoid additional defenders when possible.

## Shortening a route

**Current rule.** [Offering a shorter route](design-decisions.md#shortening-a-manual-route-confirmed) saves redrawing but can leave a unit short of an intended objective or cover.

**Test.** Draw five steps with four points. Place a friendly unit on step four and check players notice the proposed stop at step three. Repeat with a hidden blocker and verify it never changes the offer.

## Additional land types

**Current rule.** [Use the eight original land types plus beach](design-decisions.md#land-terrain-scope-initial-playtest). More terrain could distinguish maps but would add movement, visibility and cover rules to learn.

**Test.** After playing with the nine types, identify tactical choices players felt were missing and rules they struggled to remember. Compare a winter or ruined-city scenario using existing terrain with a proposed snow, ice, rubble or ruins tile. Consider an addition only if the new choices justify the extra complexity.

## Water depth and naval routes

**Current rule.** [One water type](design-decisions.md#water-terrain-initial-playtest) simplifies map reading and editing but removes depth as a way to distinguish naval routes.

**Test.** After playtesting an island map with a narrow shortcut and a longer offshore route, check whether players consistently ignore one route. Compare with a proposed shallow shortcut accessible only to smaller vessels. Revisit depth categories if they create meaningful choices worth the extra rules.

## Beaches and landing access

**Current rule.** [Beaches](design-decisions.md#beaches-confirmed) share desert properties and permit lander arrivals. Familiar terrain costs simplify movement, but players need to recognize landing sites.

**Test.** Place a beach beside coastal desert. Ask players to predict movement costs and landing eligibility. Compare one exposed beach with several dispersed beaches and check whether defenders can shut down landings too easily.

## Beach-only landings

**Current rule.** Restricting landings to beaches concentrates defenses at identifiable entry points.

**Test.** Compare a single defended beach against two separated beaches with the same defenders. Check whether the attacker has viable landing options and whether beach placement needs map validation.

## Bridges and landing routes

**Current rule.** [Bridges](design-decisions.md#bridges-initial-playtest) provide ground access across water but may concentrate combat at a single crossing.

**Test.** Connect two islands with a bridge and offer a beach landing on the flank. Compare route choices with the crossing defended and undefended. Check whether landers still have a useful role.

## Naval passage under bridges

**Current rule.** All bridges preserve naval passage, keeping channels usable even where a road crosses the water. The deck may obscure units underneath.

**Test.** Send a vessel through a narrow bridged channel. Check whether players can follow its route and distinguish the two travel surfaces from different camera angles.

## Opponents sharing a bridge tile

**Current rule.** A tank and an enemy vessel can stop on separate surfaces of the same tile. This prevents cross-domain blockades but may complicate target selection.

**Test.** Stop a visible enemy vessel under a visible tank. Inspect both from above and at an angle. Check whether players can identify each owner and select either legal target.

## Bridge crossing speed

**Current rule.** Road costs keep movement consistent across a bridge but allow fast wheeled advances.

**Test.** Approach a six-tile deck with 3 movement points. Compare wheeled and tracked advances of six and four tiles. Check whether wheeled units can routinely rush a defended crossing.

## Exposure on open bridges

**Current rule.** Clear fire lanes and zero deck cover make bridge defenders dangerous even when crossing costs are low.

**Test.** Defend a straight span with overwatch. Compare foot and wheeled crossings against the same defender. Check whether exposed approaches leave attackers practical ways to cross.

## Sight beneath a bridge

**Current rule.** Opaque decks shelter units from observers on the opposite surface. Enemies sharing a tile may lose sight of one another.

**Test.** Move a visible vessel beneath an enemy tank with no other observers. Compare with a second observer looking along the water under the span. Check players understand which observer can still see the vessel and when a last-seen marker appears.

## Direct fire through a bridge

**Current rule.** Spotting cannot enable a shot through the deck. This makes cover predictable but may frustrate players who see a target in range.

**Test.** Use a scout to reveal a vessel beneath the deck. Compare legal lines of fire along the channel with blocked shots through the deck. Check whether players can explain the difference.

## Blasts crossing a deck

**Current rule.** A bridge deck stops direct fire but halves blast damage passing through it. Occupants may expect complete protection.

**Test.** Compare a 40-point blast above and below the deck with eligible units on both surfaces. Check that players predict 40 on the impact surface and 20 across the deck before other modifiers. Repeat with a hidden occupant and check for information leaks.

**Choosing a surface.** [Independent visibility](design-decisions.md#bridges-initial-playtest) prevents bypassing the deck but can make a visible crossing seem untargetable. Show only the deck, then add an observer along the channel. Confirm water targeting appears only with water visibility, regardless of occupants. Compare equal elevations and oblique sight across the deck. Place a submarine below. Test observation from the deck, an aircraft, a ship underneath and a sonar scan along the water.

## Uneven bridge approaches

**Current rule.** A flat deck at the higher bank keeps the span simple but can exclude vehicles from steep approaches.

**Test.** Compare banks at 0 and +1 with banks at 0 and +2. Check whether mapmakers anticipate that only foot units can negotiate the second lower approach. Verify reverse crossings obey descent limits.

## Destructible bridges

**Current rule.** Bridges remain intact throughout a match. This preserves access to objectives but removes the option to delay a pursuit by demolishing a crossing.

**Test.** After playtesting, revisit demolition on two maps. Give one a single bridge to an objective and the other a second crossing or viable beach landing. Compare permanent bridges with a simulated demolition during retreat. Record stranded units, objective access, delays and stalemates. If demolition adds worthwhile choices, review rebuilding and the fate of units on and under the span before adopting it.

## Rivers and vessel access

**Current rule.** Rivers use ordinary water, simplifying navigation but potentially allowing large vessels far inland.

**Test.** Compare a one-tile river beneath a bridge with a wide channel using [ordinary water access](design-decisions.md#surface-vessel-access-initial-playtest). Check whether inland access overwhelms ground defenses or makes river width irrelevant.

## Looking over forests

**Current rule.** A single level of clearance lets sight bypass intervening forests. This makes ridges useful but may weaken forest screens.

**Test.** Compare sight through two forests at 0 with both endpoints at 0 and then at +1. Check whether players understand why the second line reaches farther and whether concealment inside the forest remains useful.

## Shooting over forests

**Current rule.** Direct fire clears trees at the sight threshold. A single level can restore substantial damage across several forests.

**Test.** Use a scout to maintain detection. Compare a 40-point shot across two forests on level ground (10) with one clearing both by a level (40). Check whether modest high ground dominates forest approaches.

## Height at a tile midpoint

**Current rule.** Sampling at the midpoint treats both directions equally but can allow part of the line to pass through an obstacle.

**Test.** Cross forest from 1.5 to 0.5 levels above ground and reverse the line. Compare a slightly lower midpoint. Check whether previews explain why one line clears and the other does not.

## Mountain clearance

**Current rule.** Mountains need two levels of clearance compared with one for trees. Distinct thresholds make rocks stronger barriers but add a rule to remember.

**Test.** Compare a line at +1 over forest and mountain at 0, then raise it to +2. Check that players anticipate which shots open and whether the two thresholds affect positioning.

## Elevated corner cover

**Current rule.** Crossing height can change the same pair of mountains from blocking a shot to granting partial cover or no cover.

**Test.** Flank a corner with mountains at 0 and +1. Compare level shots at +1, +2 and +3. Expect a block, 10% reduction and clear shot respectively. Reverse direction and check preview consistency.

## Raised banks at corners

**Current rule.** One obstructed side gives 10% direct cover regardless of bank height. This simplifies previews but may undervalue cliffs.

**Test.** Compare a low bank, a cliff and a mountain on one side of a corner. Check whether players predict the same 36 damage from a 40-point shot in all three cases.

## Repeated partial cover

**Current rule.** Multiplying by 0.9 per partial corner rewards layered defenses but can penalize long diagonal shots.

**Test.** Compare otherwise identical shots across zero, one and two partial corners. Check damage of 40, 36 and 32 and whether players routinely avoid diagonal firing lanes.

## Fixed flight elevation

**Current rule.** A single flight elevation simplifies movement and sight previews but removes low flight as a way to seek cover.

**Test.** Fly over a valley and then a ridge. Compare detection from both sides, ask whether players expect the aircraft to change height and check whether routes still matter.

## Flight clearance

**Current rule.** Flight at +5 clears all mountains on level lines but descending lines can still intersect terrain.

**Test.** Compare two aircraft on opposite sides of a +3 mountain with an aircraft and a ground observer in the same positions. Check whether players can anticipate the geometric difference.

## Air and ground sight ranges

**Current rule.** Base sight range avoids large altitude bonuses and penalties but reduces the scouting value of altitude itself.

**Test.** Give ground and airborne observers sight 4. Compare unobstructed detection at horizontal distances 4 and 5 over low and high ground. Check whether players can predict detection and whether aircraft can scout effectively.

## Aerial scouting and ridges

**Current rule.** Aircraft use normal obstruction checks, so nearby ridges can hide ground targets even within base sight range.

**Test.** Place a plane at +5 and a tank at 0 four tiles apart. Move a +2 plains ridge from one tile away from the plane to one tile away from the tank. Compare clear and blocked sight and ask players to predict each result.

## Aerial forest searches

**Current rule.** Aircraft must fly overhead or orthogonally adjacent to spot ground occupants in forests. This allows close scouting while preserving distant concealment.

**Test.** Fly diagonally adjacent, orthogonally adjacent and overhead. Compare detection and sighting pauses while sweeping a three-tile-wide forest. Check whether one pass reveals too many units.

## Air attack angles

**Current rule.** Direct attacks to and from aircraft respect obstacles. A scout can reveal a target that an aircraft cannot hit.

**Test.** Spot a tank behind a ridge with a ground scout. Move the aircraft laterally to clear the shot while staying in range. Check whether players can identify the obstruction and find a firing position.

## Ground cover beneath aircraft

**Current rule.** Underlying terrain does not protect airborne targets. Aircraft cannot use forest or urban cover to reduce incoming damage.

**Test.** Compare identical attacks on airborne targets above plains, forest and urban ground. Check whether players expect identical damage and distinguish target cover from intervening obstacles.

## Armor before terrain

**Current rule.** Armor applies first. Cover reduces the remaining damage proportionally, which can make armor less decisive in cover than applying a flat deduction last.

**Test.** After playtesting, explicitly revisit armor-first versus terrain-first using the same armored target on plains and in 50% cover. For illustration only, a flat 10 deduction from 40 gives 15 in cover versus 10 if deducted last. Compare attacks needed to dislodge defenders.

## Minimum damage and repeated weak hits

**Current rule.** Any positive result deals at least 1 damage. This preserves the value of weak attacks but may make many low-damage hits disproportionately effective.

**Test.** Compare attacks with final unrounded values of 0, 0.1, 0.4 and 1.4. Expect 0, 1, 1 and 1. Track whether rapid attackers consistently overcome heavy cover through minimum damage.

## Immunity and missing attack options

**Current rule.** [Immune defenders](design-decisions.md#damage-immunity-and-attack-options-confirmed) are excluded from attack options. A brief explanation helps players distinguish immunity from an interface issue.

**Test.** Inspect an immune defender in range and a vulnerable defender beside it. Verify only the vulnerable target is suggested and the immune target explains the damage type. Try a tank cannon against an airborne fighter. Compare a visible empty tile with one containing a concealed immune unit and check for identical area previews.

## Target restrictions and immunity

**Current rule.** Weapon eligibility and immunity have separate explanations. Both remove attack options but only immunity applies across weapons sharing that damage type.

**Test.** Compare a tank cannon and an eligible anti-air cannon with the same damage type against a visible airborne fighter. Repeat with a target immune to that type. Check whether players can identify which weapon or damage type to switch to.

## Explosions behind trees

**Current rule.** Intervening forests weaken direct fire but leave splash unchanged. This favors area attacks against forest screens.

**Test.** Compare a 40-point blast across one forest hitting plains and forest occupants. Expect 40 and 30 before other modifiers. Check whether players understand why the intervening trees have no effect.

## Mountain and ridge overlap

**Current rule.** Mountains and raised ground form a single barrier where continuous. This avoids double reductions but gives a thick ridge the same protection as a narrow one.

**Test.** Send 40 splash through a raised mountain and then through a mountain and ridge separated by clear ground. Compare 20 and 10 damage before cover. Check whether players identify the gap correctly.

## Splash crossing corners

**Current rule.** One solid side reduces direct fire but leaves splash unchanged. Two solid sides halve splash as one barrier.

**Test.** Compare 40 splash across a clear corner, one raised bank and two raised banks. Expect 40, 40 and 20 before cover. Check whether players distinguish direct-fire penalties from splash protection.

## Blast eligibility and targeting

**Current rule.** A weapon’s blast can have different eligibility from its targeting rules. This allows specialization but can make overlapping units confusing.

**Test.** Preview a blast affecting ground units and buildings with a friendly aircraft overhead. Compare with a blast that also affects aircraft. Verify friendly warnings reflect visible eligible targets and hidden occupants never change the preview.

## Special blast patterns

**Current rule.** Diamonds keep area previews predictable but limit directional attacks.

**Test.** After playtesting, compare a diamond against a proposed line barrage on a convoy and a compact formation. Check whether changing the shape creates distinctive tactical choices worth learning another pattern.

## Shared unit health

**Current rule.** A 100 HP scale makes damage easy to compare. Differences in durability depend heavily on armor and terrain.

**Test.** Compare infantry and tanks against identical attacks in the open and in urban cover. Record hits to destruction and whether the classes feel sufficiently distinct.

## Full effectiveness at low health

**Current rule.** A unit at 1 HP remains fully effective, preserving comeback opportunities and rewarding concentrated fire.

**Test.** Compare finishing a 5 HP threat with injuring a healthy one. Track how often weakened survivors decide fights and whether focusing fire dominates target selection.

## Immediate destruction

**Current rule.** A destroyed unit leaves play immediately. A finishing shot can cancel an imminent activation or release an occupied building without a rescue window.

**Test.** Destroy an occupier just before its scheduled activation. Check the factory resumes with its stored delay and the unit never acts. Repeat with a concealed casualty and check the attacker receives no hidden kill information.

## Clearing wrecks immediately

**Current rule.** No wreck remains to block movement or grant cover. This keeps routes usable but removes a way to delay pursuit.

**Test.** Destroy a tank blocking a bridge and advance a second unit immediately. Check whether players understand when the tile opens and whether a destroyed defender delays attackers enough.

## Repairing fully effective survivors

**Current rule.** Surviving units can recover HP. Retreating saves valuable units but repeated repair cycles may prolong battles.

**Test.** Compare withdrawing a 10 HP tank for repairs with fighting on. Track time away from combat, repeated returns and total match length.

## Fixed and mobile repairs

**Current rule.** Buildings and mobile providers support both retreat and field repairs. A safe mobile provider could make facilities redundant.

**Test.** Compare a distant front supplied by a support unit with one relying on a rear facility. Track how often players withdraw, target support units or ignore repair buildings.

## Repair timing and initiative

**Current rule.** The provider acts on its own schedule, preserving the recipient’s AP. Survival can depend on whether support activates before an enemy.

**Test.** Place a damaged unit in range of support. Swap the order of the support provider and an enemy able to finish it. Compare rescue opportunities and whether players can predict the outcome.

## Committing AP to repairs

**Current rule.** Repairs spend all remaining AP. Moving first reduces the repair bonus, but neither sequence earns a recovery discount.

**Test.** Compare a 2 AP provider repairing in place and moving first. Check whether players expect a recovery discount after repairing in place and how often committing to a repair leaves support exposed.

## Short repair range

**Current rule.** Repairing at horizontal distance 0 or 1 keeps support close to danger. Limited space may restrict access around facilities.

**Test.** Compare a damaged tank on a facility, beside it and diagonally adjacent. Repeat on a crowded front with mobile support. Check whether nearby units routinely prevent repairs.

## Repair strength and positioning

**Current rule.** Extra AP improves repair output by less than the base amount. Stationary providers gain efficiency while mobile providers can still rescue units.

**Test.** Compare repairing in place at 2 AP with moving and repairing at 1 AP. Track whether the bonus discourages repositioning even when a safer tile is available.

## Repair rate and incoming damage

**Current rule.** Repairs restore 20, 30 or 40 HP at 1, 2 or 3 AP. Strong providers can offset entire attacks.

**Test.** Match a 30-damage attacker against a 2 AP repair provider with equal activation delays. Vary their speeds and check whether fights stall or a damaged side can recover.

## Free repairs and attrition

**Current rule.** Repairs have no resource charge. This helps financially weaker players recover but may let defensive positions hold indefinitely.

**Test.** Compare prolonged pressure on a facility with and without mobile repair support. Track net HP changes, turns without progress and whether limited income still matters.

## Support unit survival

**Current rule.** Mobile support units cannot repair themselves. Targeting them can disrupt field repairs but may encourage mandatory support pairs.

**Test.** Compare a lone provider and two providers under intermittent fire. Track retreat frequency and whether players consistently deploy support in pairs.

## Concentrating repair providers

**Current rule.** Multiple providers can restore one target before it acts again. This rewards coordination but may erase a full attack sequence.

**Test.** Place two providers behind a damaged tank at a choke point. Compare clearing the tank with attacking support first. Track how often focused repairs prevent progress.

## Specialized repair providers

**Current rule.** Each repair provider has its own recipient list. Specialization creates distinct roles but may make it difficult to assemble useful support.

**Test.** Send mixed forces to two providers with different eligibility lists. Check whether players predict valid pairings before moving and how often they bring incompatible support.

## Repairs across elevations

**Current rule.** Repairs reach one level up or down. This rules out cliffside repairs but can make a nearby provider inaccessible.

**Test.** Place a damaged unit beside support with height differences of 0, 1 and 2. Check whether players predict valid positions before moving. Repeat near a bridge and at a landing site.

## Uniform air movement

**Current rule.** Flight costs 1 point per step. Ground obstacles do not slow aircraft, so they can bypass long ground detours.

**Test.** Compare equal-length air routes over plains, water and mountain, then race aircraft against ground units around a barrier. Check whether air speed and range leave enough warning to respond.

## Landing sites and reach

**Current rule.** Aircraft require a designated landing facility. This creates strategic destinations but may restrict operations far from base.

**Test.** Route a damaged aircraft back to a nearby facility, then repeat from across a large map. Check how long the aircraft stays out of action and how losing access changes its options.

## Landing and movement cost

**Current rule.** Landing spends all remaining AP and ends the activation. This prevents immediate takeoff but costs more recovery time for aircraft landing early.

**Test.** Compare [landing during a move](design-decisions.md#landing-during-movement-confirmed) with 1 and 3 AP, then landing directly from overhead. Verify all successes leave 0 AP and the full cooldown. Fly overhead on the last AP without declaring touchdown and verify no late landing. Repeat with occupied air above the facility during approach and launch, including a forced return to the original ground slot. Check whether last-AP arrivals give defenders adequate interception opportunities.

## Taking off and attacking

**Current rule.** Takeoff is included in the first move, so even 2 AP aircraft can launch and strike in one activation. This makes airfields responsive but may limit reaction time.

**Test.** Launch a 2 AP aircraft toward a nearby target with and without enemy overwatch. Compare its reach with an already airborne attacker and check whether defenders can anticipate a strike.

## Aircraft fuel and patrols

**Current rule.** Aircraft can stay airborne indefinitely. This saves bookkeeping but can make airfields less important.

**Test.** After playtesting, review how long aircraft patrol without landing and how often players return voluntarily. Compare an extended patrol with a proposed fuel limit and assess whether return trips add decisions worth tracking.

## Crowded airspace

**Current rule.** One aircraft per airborne tile simplifies targeting but restricts concentrated air formations.

**Test.** Position aircraft over occupied ground near a busy airfield. Check whether players understand which air tiles are free and whether congestion delays departures.

## Flying through enemy formations

**Current rule.** Even enemy aircraft permit passage, so a patrol cannot seal a route by occupying it. The destination must still be free.

**Test.** Fly through a line of enemy fighters to an empty air tile. Compare an endpoint occupied by a fighter. Check whether players understand why passing is legal but stopping is not, and whether patrols can defend a corridor.

## Parking and ground defense

**Current rule.** A parked aircraft uses the ground slot. This makes occupancy easy to see but prevents stationing a ground defender there at the same time.

**Test.** Try landing at an airfield guarded by a friendly tank, then move the tank aside. Check whether players understand why the fighter can land now and another aircraft can still fly above it.

## Targeting after landing

**Current rule.** Landing changes target eligibility. A fighter can escape air-only threats by landing but becomes vulnerable to ground weapons.

**Test.** Inspect the same fighter before and after landing with a tank and an air-only defender. Verify eligibility and explanations switch and players can distinguish the fighter from the facility.

**Urban parking.** If urban facilities are permitted, [25% urban cover](design-decisions.md#urban-cover-initial-playtest) matches vehicle protection but could make exposed aircraft too safe. Compare a parked fighter on plains and urban terrain with 40 direct or indirect damage after armor. Expect 40 and 30 respectively. Repeat against an eligible airborne target above the same tiles and expect 40 on both.

## Interception without pursuit

**Current rule.** Standard overwatch covers approaching aircraft without moving defenders. An enemy can bypass coverage or draw the one shot with a decoy.

**Test.** Send a decoy through an armed fighter’s range followed by a valuable aircraft. Compare with a route around coverage and check whether defenders can protect airspace without pursuit.

## Takeoff under fire

**Current rule.** Takeoff can trigger interception before the first horizontal step, making launches predictable but exposing aircraft to blockades.

**Test.** Cover only the launch tile with air overwatch. Compare launching before and after destroying the defender. Verify a destroyed aircraft makes no horizontal move.

## Landing under overlapping fire

**Current rule.** Separate approach and touchdown checks expose landing aircraft to both air and ground defenders.

**Test.** Cover the approach with an air-only defender and the ground slot with a tank. Verify a survivor can face both. Repeat with a single dual-purpose defender and confirm it fires at most once.

## Large ships inland

**Current rule.** Surface vessels face no channel width restrictions. Large ships can threaten inland objectives along narrow rivers.

**Test.** Navigate a large vessel upriver beneath a bridge. Compare its influence on inland objectives with a smaller vessel and check whether river access undermines land defenses.

## Sailing speed in channels

**Current rule.** A river costs the same per tile as open sea. This simplifies planning but can make upriver advances unexpectedly fast.

**Test.** Race a vessel along five sea tiles and then five narrow river tiles. Compare response time for defenders along each route.

## Naval blockades

**Current rule.** Friendly passage keeps convoys moving but one enemy ship can block a narrow channel.

**Test.** Route a convoy through a friendly ship beneath a bridge. Replace it with an enemy ship and compare the effort required to reopen the route with taking a detour.

## Submarine state choices

**Current rule.** Submarines can switch between two states. This adds control but one state may dominate if the other offers too little benefit.

**Test.** Compare patrol, attack and retreat choices with [1 AP transitions](design-decisions.md#diving-and-surfacing-confirmed) and [submerged detection](design-decisions.md#submerged-detection-confirmed). Record how often players choose each state and why.

## Diving beneath blockades

**Current rule.** Submarines can bypass a surface blockade but cannot surface beneath a ship.

**Test.** Move beneath an enemy ship in a one-tile river. Attempt to surface there and again beyond it. Check whether the player can distinguish open underwater passage from a blocked surfacing location.

**Hidden slots.** [Paying for contact](design-decisions.md#blocked-transitions-confirmed) limits free searches but may leave AP to escape. Where concealment permits, compare an apparently vacant slot with a hidden blocker during surfacing, diving and landing. Verify identical previews, then contact, 1 AP spent in total, no undo and no reaction for the failed transition. Compare with visible occupancy. Approach a blocked facility with 3 AP under air and ground overwatch. A survivor should have 2 AP and face only the actual approach reactions.

## Submarine transitions and AP

**Current rule.** Changing state costs 1 AP. A 2 AP submarine can change state and move or attack, reducing flexibility but allowing a rapid response.

**Test.** Compare approaching submerged with diving just before an attack. Check whether the AP cost creates a meaningful choice and whether players anticipate the remaining actions.

**Surfacing under watch.** [State changes alone draw no shot](design-decisions.md#diving-and-surfacing-confirmed), allowing a 2 AP ambush inside coverage. Surface and attack in place, then repeat with a horizontal step instead of attacking. Expect only the eligible step to draw fire. Repeat with diving and an eligible underwater reaction where detection permits. Track whether patrols can still protect a channel.

## Submerged speed

**Current rule.** Submerged steps cost 50% more than surface steps. Slower travel encourages surfacing but can make repositioning costly.

**Test.** Compare surfaced and submerged approaches to an objective six tiles away. Track arrival time, exposure and how often the speed benefit justifies spending AP to surface.

## Overhead submarine detection

**Current rule.** Sonar is unnecessary directly overhead. This gives units without sonar a way to search but may weaken dedicated escorts.

**Test.** Move a ship without sonar beside a submerged submarine and then directly above it. Compare a sonar patrol and check whether systematic searches without sonar are too effective.

## Active sonar and patrols

**Current rule.** Scanning costs AP, forcing a choice between searching and other actions. A submarine can evade a patrol between scans.

**Test.** Compare an escort searching every activation with one moving alongside a convoy. Check whether the AP cost leaves practical opportunities to respond to detected submarines.

## Two AP sonar scans

**Current rule.** A 2 AP scan can consume an entire activation, encouraging coordination but limiting independent hunters.

**Test.** Compare a 2 AP escort scanning alone with one paired with a friendly attacker in the same group. Track whether a contact remains useful before it disappears.

## Sonar duration and group timing

**Current rule.** Scan reveals end with the active group. This protects submarines from prolonged tracking but a 2 AP scanner acting alone may have no opportunity to attack.

**Test.** After playtesting, compare a lone 2 AP scanner, a scanner with a same-group attacker and an attacker due one tick later. Test both End and timeout. Compare successful follow-up attacks and the usefulness of last-seen markers against a longer reveal.

## Submarine scanning review

**Current rule.** Active sonar costs 2 AP. Directly overhead detection is free. Scanning may be too expensive or too reliable relative to other searches.

**Test.** Revisit the entire scanning system after playtesting. Compare convoys using overhead searches alone, occasional scans and repeated scans against stationary and moving submarines. Record AP spent, empty scans, detections, successful attacks and escapes. Review cost, range, coverage, duration and whether active sonar earns its place alongside overhead detection.

## Sonar shadows near land

**Current rule.** Sonar uses diamond distance with land blocking the scan line. Islands create hiding places even within scan range.

**Test.** Place equally distant submarines in open water and behind a peninsula. Verify only the first is detected and check whether players anticipate the gap before paying 2 AP.

## Sonar along a headland

**Current rule.** A single flanking land tile allows a diagonal scan to pass. Two block it, matching sight rules.

**Test.** Scan diagonally beside one beach tile and then between two. Check whether players anticipate the changed coverage and can position the scanner accordingly.

## Sonar radius and search coverage

**Current rule.** Radius 4 can cover 41 open-water tiles, but coastal obstacles reduce that area. A single scan may dominate narrow maps.

**Test.** Compare radius 3, 4 and 5 on open water and near a peninsula. Record coverage, detections per 2 AP and escape routes. Review results alongside the overall scanning callback.

## Sonar and counter-detection

**Current rule.** Owners of detected submarines briefly see the scanner. This gives them a response opportunity but risks exposing an otherwise concealed escort.

**Test.** Scan two submarines belonging to different players while a third player has only a surface vessel nearby. Check both submarine owners see the reveal, the third player gains no information and normal fog resumes afterward.

## Empty sonar scans

**Current rule.** Empty scans are irreversible because ruling out a submarine position is useful intelligence. A misplaced scan can waste a full activation.

**Test.** Preview two channels, then scan an empty one. Check that switching units cannot recover the AP and players understand which area they searched. Compare with a successful scan.

## Submerged weapon restrictions

**Current rule.** Selected weapons can fire underwater. This supports ambushes but adds restrictions to weapon selection.

**Test.** Compare a submarine with a submerged-capable weapon to one that must surface to use its chosen weapon. Check whether players anticipate the AP cost of reaching a firing state.

## Revealing a submarine ambush

**Current rule.** Standard attack visibility gives defenders a last-seen position after a direct attack, making counterattacks easier.

**Test.** Attack directly while submerged beyond sonar coverage. Verify temporary reveal and subsequent last-seen behavior. Compare with an eligible indirect attack and check whether direct attacks remain worthwhile.

## Submarines near landing sites

**Current rule.** Submarines can operate beside beaches and in narrow rivers. A coastal ambush may leave landing forces little room to search.

**Test.** Approach a beach with and without a sonar escort. Compare narrow and open approaches. Check whether overhead detection gives unescorted landers a practical chance.

## Submerged contact and sonar

**Current rule.** A submerged enemy blocks underwater movement. Contact reveals it, making a risky move a possible alternative to a 2 AP scan.

**Test.** Probe a narrow channel with an undetected submerged blocker and compare with scanning first. Check AP cost, forced stop and whether direct contact becomes a routine substitute for sonar.

## Bringing landers ashore

**Current rule.** Landers can unload from adjacent water onto a beach or beach first and unload beside the craft. A [beached lander occupies the ground slot](design-decisions.md#beached-lander-occupancy-confirmed). This keeps occupancy predictable but a parked craft can monopolize a narrow landing site.

**Test.** Compare both approaches on a narrow beach and a broad shoreline. Record exposure to naval and ground attacks, how far passengers advance and how often each approach is chosen.

On a single beach tile, move friendly infantry aside and beach a lander. Check that the infantry cannot undo their departure while the lander holds their former slot. Bring up a second lander and measure how long the first can deny it access.

## Beached landers under fire

**Current rule.** Both ground and surface vessel weapons can target a beached lander. Beaching cannot evade ship-only fire, but overlapping defenses may make offshore unloading dominant.

**Test.** Put a ship-only defender and a ground-only defender in range with clear sight. Compare unloading offshore with beaching under their overwatch. Check that the ship-only defender retains eligibility ashore and each stance fires at most once. Record how often passengers reach land.

**Blast exposure.** Either domain can also cause splash damage, increasing the risk of unloading near other targets. Place the beached lander one tile from a radius-1 impact on level open terrain. Compare ground-only, surface-only and combined 40-damage blasts. Expect one 40-point hit before modifiers in each trial. Repeat with a friendly lander and check for a single warning for that unit.

**Boarding exposure.** Both boarding positions allow evacuation, but offshore pickup can keep the craft beyond ground-only fire. Compare boarding from the beach with boarding from inland beside a beached lander under ground-only overwatch. Check diagonal attempts fail and record losses to passengers and craft for each approach.

## Boarding and initiative

**Current rule.** Either participant can initiate boarding and pay AP. This reduces waiting but may let players shift costs to preserve the faster unit’s recovery discount.

**Test.** Schedule infantry at tick 8 and a lander at tick 10 with an enemy at tick 9. Reverse the friendly order, then put both in one group. Compare exposure, AP saved, departure time and whether switching lets players board the same passenger twice.

**Rapid pickup.** A 1 AP pickup may leave little time for counterplay. Compare a waiting lander with 2 AP loading and retreating against one that spends 1 AP approaching and its last AP loading. Track whether defenders can intercept either evacuation before the lander escapes.

**Transfer dependencies.** Move a lander into range, move an unrelated unit and board a passenger with pending overwatch. Verify neither the approach nor the canceled stance can be undone, while the unrelated move stays private and reversible. Repeat after moving into unload range with clear and secretly blocked exits. Check the approach stays locked, only a successful unload moves the passenger and End and timeout each apply recovery once.

**Frozen countdowns.** Freezing prevents banking a ready attack on a long voyage but favors picking up passengers just before their turn. At tick 8 board passengers due at 9 and 14 in separate trials. Unload at tick 20 and expect activation at 21 and 26 respectively. Compare exposure before acting and check that a hidden passenger’s countdown never appears to opponents.

**Active passengers.** Group fresh 2 AP infantry with a lander. Give the infantry a normal 12-tick delay. Compare paying for boarding themselves with letting the lander pay. After unloading at tick 20, expect infantry at 29 and 26 respectively. Repeat with timeout and check whether the 3-tick advantage routinely outweighs saving lander AP.

**Same-tick pickup.** At tick 8 order a lander, visible enemy and fresh 2 AP infantry by descending speed. Give the infantry a normal delay of 12. Have the lander pay before the enemy acts and unload at tick 20. Verify no infantry turn at 8 or 20 and a turn at 21. Repeat with the enemy hidden, absent and revealed only after group start. Expect tick 26 in all three cases. Compare scouting before the group opens with collecting the passenger one tick early. Track whether players deliberately seek a visible interruption.

## Unloading and exposure

**Current rule.** Unloading costs the lander 1 AP per passenger. A larger load could require several activations under fire.

**Test.** Give a lander 2 AP and compare starting in position with spending 1 AP approaching. Unload one passenger in each trial. With a normal 12-tick delay and no further actions, expect 9 and 12 ticks respectively. Repeat with two passengers aboard and measure time exposed before both are ashore.

**Steep exits.** Respecting passenger step limits prevents cliff shortcuts but can strand vehicles. Give a beach at 0 one vacant inland exit onto plains at +2. Compare foot and tracked unloading, then lower the exit to +1. Check whether players discover the restriction before committing the lander.

**Offshore transfers — revisit after gameplay testing.** Passenger elevation limits make offshore access predictable but may exclude vehicles from otherwise usable beaches. Test water at 0 with beaches at +1, +2 and +3 in both directions. Expect all three ground classes at +1, foot only at +2 and none at +3. Compare with unrestricted transfers and record stranded units, cliff shortcuts and viable evacuation routes.

**Evacuation from steep ground.** Reverse the steep exit test for boarding. Have each participant attempt to initiate. Verify that changing who pays cannot extract a tracked unit across a two-level drop and check whether a one-level approach offers a practical escape.

**Lander access.** A one-level limit prevents carrying vehicles over steep banks but can concentrate landings. Compare beaching and returning to water at differences of 1 and 2. At 2 verify that foot passengers can still transfer offshore under the playtest rule. Defend the only low beach and check whether vehicles have any practical approach.

**Approach speed.** Including beaching in a move can compress the defender’s response window. Start a 2 AP lander two water steps from the final beach step with sufficient movement. Compare sailing in and unloading against a defended approach with visible overwatch. Check exposure on each step and whether a surviving lander still has 1 AP before unloading.

**Beach exits.** Any legal orthogonally adjacent water exit is available immediately. This simplifies withdrawal but can bypass naval defenses. Beach from the sea on a one-tile strip beside an inland lake and exit into the lake without shifting. Repeat after moving sideways and back. Block the seaward approach and compare with a coast offering only one exit. Check whether landers undermine blockades or make isolated waters too easy to reach.

**Crossing costs.** Uphill approaches can delay arrivals. With 3 movement points, sail two level water steps and compare landing at equal elevation with landing one level up. The level route costs 3 and the uphill route needs 4. Check whether players anticipate the stop and whether exposed waiting makes higher beaches unattractive.

**Lateral cost.** Beach travel is slower than sailing but short shifts can save distance. Compare moving three tiles along a straight level beach (6 points) with returning to water, sailing three steps and beaching again (5 points). Check whether players exploit repeated transitions to avoid ground-only threats and how often the craft blocks incoming landers.

**Lateral slopes.** A one-level limit prevents cliff shortcuts but can divide landing zones. Compare a direct beach step from 0 to +2 with two steps through +1. Verify the direct step is blocked in both directions and the stepped route costs 6 uphill or 4 downhill. Check whether vehicles can still reach useful unloading sites.

**Shoreline access.** Lateral travel stays near water but sharp bends can interrupt it. Try a beach with only diagonal water, then adjacent water two levels below, then one level below. Only the last qualifies. Add a hidden surface blocker to that water tile and verify unchanged beach previews and normal contact on attempted exit.

**Probing unload sites.** Contact can reveal a hidden defender without exposing the passenger. Use a test blocker concealed even at adjacency. Compare previews against an empty tile, then attempt unloading with 2 AP. Expect 1 AP left, a five-second alert and no undo. Try another exit and check whether probing displaces scouting. Ordinary forest concealment alone is insufficient at adjacency.

**Overwatch on unloading.** A passenger can die before its next turn. Cover a beach with a ground-only defender and unload from offshore. Compare with beaching first so the lander draws the shot. Check that each stance fires at most once and whether using the craft to absorb fire dominates.

**Boarding under watch.** Arm ground overwatch after infantry reach a beach and have them board from that position. Compare with infantry entering after the stance is armed. Verify only the approach draws fire and check whether prepositioned troops escape too easily.

## Cargo secrecy

**Current rule.** Opponents cannot inspect cargo. Empty decoys can draw attacks, but defenders may feel unable to prioritize targets.

**Test.** Show two otherwise identical landers, one empty and one loaded out of sight. Compare models, tooltips, selection, timeline and replay for leaks. Repeat after a scout witnesses boarding. Record targeting choices and how often decoys absorb overwatch.

**Partial observation.** Visible changes alone may make a disappearance confusing. Repeat pickup and unloading with observers seeing only the craft, only the passenger or both. Compare live and shared-screen playback, including sound, camera, logs and markers. Check neither hidden participant is identified and ask what each observer inferred.

**Timing inference.** [Accurate schedules](design-decisions.md#inference-from-visible-initiative-confirmed) support planning but can suggest hidden AP expenditure. At the next normal refresh compare a visible stationary 2 AP lander with normal delay 12 after waiting (6) versus an unseen pickup or unload (9). Put another actor due in 8 ticks between those outcomes. Expect the order to change, with identical cues for both transfers. Compare live and local replay. Ask what observers infer and check for direct action, cargo or casualty feedback. Repeat with other unseen AP costs where legal.

**Loss of passenger sight.** Boarding can remove a target. On flat open ground put a sight-4 passenger between a sight-2 lander and an enemy three tiles from the lander. Board the passenger and check that the enemy leaves the forecast and a marker remains. Repeat with a second observer maintaining sight.

## Sheltering passengers

**Current rule.** A surviving lander shields passengers from direct fire and blasts. Repeated pickups could shelter vulnerable troops during bombardment.

**Test.** Board a 10 HP unit and apply a blast dealing 40 damage to its 100 HP lander. Verify 60 HP on the craft and 10 on the passenger. Repeat with direct fire and compare against leaving the unit ashore. Check whether repeated boarding becomes safer than withdrawing.

**Overwatch cancellation.** A pickup can waste an unused reaction. Collect a defender with armed overwatch and unload it near an enemy route. Verify no shot before rearming. Repeat with a pending 2 AP stance in the lander’s group. Compare boarding directly with undoing the stance first. Check that only a prior undo restores AP and that opponents never see the pending stance.

## Lander capacity

**Current rule.** Each eligible unit fills one slot. Equal space requirements simplify loading but may favor carrying the strongest units.

**Test.** Once eligibility is set, compare equal numbers of light, heavy and mixed passengers on the same approach. Record trips, AP spent unloading, combat power delivered and whether lighter units are routinely left behind.

**Two slots for playtesting.** Compare one, two and three slots with four eligible units waiting to cross. At full loads where possible, expect four, two and two outbound trips respectively. Compare unloading onto one open tile versus two. Track time to establish a foothold and losses per intercepted trip.

**Loss of a loaded lander.** A single finishing hit can destroy three units. Compare sinking an empty, half-full and full lander, then repeat ashore. Verify only passengers still aboard are lost with the craft, none return to the timeline and opponents receive no hidden casualty counts. Track whether players avoid using both slots.

**Transport relays.** Reboarding waits for the passenger’s next activation. Unload at tick 20 with 3 ticks remaining and try a second pickup at 21, before activation on 23 and after activation starts. With a lander already in range, verify legal boarding prevents a skip. Then start the lander out of range in the same group as an otherwise boxed passenger. Let the passenger skip, move the craft alongside and collect it. With normal delay 12, unload at 30 and expect activation at 36, including after timeout. Check for duplicate turns, repeated discounts and missed rescue opportunities.

## Suppression

**Deferred.** Initial overwatch deals damage without suppression. This preserves predictable movement but may make it difficult to slow surviving attackers.

**Test.** Send 2 AP infantry across a road through one overwatch shot, then attack with the remaining AP if they survive and have a legal target. Compare a covered detour and an unguarded crossing. Record how often defenders delay an advance without a kill before reconsidering suppression.

## Immobilization

**Deferred.** Surviving units retain mobility. Defenders cannot pin them with a disabling hit, but repeated movement denial could remove opportunities to respond.

**Test.** Ambush a tank near a repair provider and let it withdraw on its next activation. Repeat with its retreat route physically blocked. Track repeated escapes and whether ordinary positioning gives defenders enough control before considering immobilization.

## Electronic warfare

**Deferred to Round 8.** Reviewing detection and countermeasures together avoids committing to unnecessary effects, but scouting balance remains open.

**Test.** If radar and jamming are proposed, compare the same scouting approach with and without interference. Track targets detected and attacks enabled. Repeat with an unseen jammer and check that previews and event logs do not disclose its position.

## Temporary stat modifiers

**Deferred.** Stable stats simplify initiative forecasts but limit support options.

**Test.** Run a race to an objective with two opposing units due at tick 12. After testing the baseline, compare a proposed temporary speed boost before the tie. Ask players to predict order and cooldowns, and check whether any forecast change reveals a hidden support action.

## Victory without HQ capture

**Current rule.** HQ capture can win against a surviving army. The alternative requires both no living units and no production capability. This avoids clearing an undefended map but temporary setbacks could be mistaken for defeat.

**Test.** Complete HQ capture with enemy tanks alive, then repeat with occupation alone. Separately destroy the final enemy unit with an operational funded factory and again with no means of production. Verify that only the latter wins by elimination. Check victory before permanent stalemate.

**Scheduled recovery.** At tick 10 remove the last unit with a funded factory due at 13. Repeat with guaranteed income at 12 sufficient for production at 13. Neither case should end at 10. Compare a factory with no funds and no future income. Track waiting time and check that an unrelated scheduled event cannot postpone defeat.

**Recovery through cancellation.** [Evaluate a legal replacement without forcing it](design-decisions.md#recovery-through-player-actions-confirmed). Leave Blue unitless with a frozen order worth 100, no cash or future income and a second producer due at 13. Verify survival at 10 if a replacement costs 100 and fits after cancellation, elimination at 101 and survival with a guaranteed additional 1. Repeat with the only exit blocked by a teammate who could move voluntarily, then with a guaranteed release. Check that a possible gift never counts, the same refund is never used twice and a declined cancellation is not an automatic skip.

**Simultaneous events.** [Independent events resolve before actors](design-decisions.md#scheduled-events-before-activations-confirmed), so even a fast unit may arrive too late. Put a [production completion](design-decisions.md#production-duration-confirmed) and another independent event at tick 120 with an enemy due to occupy the factory. Reverse event listing order. Expect one result check after both events, then ordinary groups if still playing. Repeat with a building activation instead of a scheduled completion, with no groups due and with a limit of 120. Check whether players understand when they must intervene.

**Batch eligibility.** [Use the board after independent changes](design-decisions.md#deployment-within-a-batch-confirmed). In a synthetic batch at 30, give Blue 28 committed, an operational producer and a clear exit. Change capacity from 24 to 32 and expect immediate deployment of a previously blocked finished order. Reverse the change with a completion at 30 and expect it to wait. Reverse the event listing in both trials. Verify identical outcomes, one result check and no extra check between changes. Repeat with the exit cleared by a group at 30 and expect a retry at 31 instead.

**Occupation as a win condition.** With no units and no other recovery, compare an enemy crossing the only factory, stopping then leaving, and remaining through End or timeout. Only committed occupation should cause defeat. Repeat with a noncapturing occupier to test whether denying production makes HQ capture too easy to bypass.

**Isolated survivors.** Leave one stranded tank with no production. Verify automatic skips alone do not eliminate its owner. Repeat with a hidden submarine. Compare time spent searching with capturing the HQ and check for indefinite delays when capture is inaccessible.

**Elimination notices.** [Naming the eliminated player](design-decisions.md#elimination-announcements-confirmed) keeps the roster clear but timing can suggest a kill. In a free-for-all sink Red’s last hidden lander with a blind blast, first empty and then fully loaded, with no production. Expect only “Red eliminated” at the check in both cases. Leave a hidden submarine alive and expect no notice. Compare attacker, uninvolved player, eliminated observer and local playback for casualty cues, marker changes and countdown leaks.

**Victory timing.** Eliminate the last defender and move onto its only factory. Compare undoing the move before End with committing through End or timeout. Verify no early result and identical outcomes for both commit methods. With timers disabled, check whether delaying End creates opportunities to prolong a decided match.

**Simultaneous wins.** Test a blast destroying both last units with no production. Expect a draw. In a separate trial kill a pending HQ capturer with friendly splash before End. Verify the capture fails. Repeat with the capturer surviving at 1 HP and verify HQ victory. Check whether players deliberately sacrifice their last unit to force a draw.

**Synthetic tie only.** Given simultaneous victory claims and one completed HQ capture, verify the [confirmed priority](design-decisions.md#simultaneous-victory-confirmed). An ordinary group cannot produce this combination because the capturer must survive. Do not count it as a playable scenario.

## Foot units and capture

**Current rule.** Foot units alone can capture. This makes escorts valuable but can leave a mobile army unable to finish a match.

**Test.** Occupy an enemy HQ with a tracked unit, then replace it with a foot unit. Verify only the latter can capture. Remove both players’ last foot units and production while each has mobile units on disconnected islands. Apply the [permanent separation test](#match-length-and-stalling), including attacks across the gap.

**Capture speed.** Start capture at tick 8 with the next activation at 17. Place a defender due at 16, then repeat with the defender due at 18. Compare response opportunities and check whether faster foot units can finish before any defender acts.

**Capture commitment.** With 2 AP and normal delay 12, start at tick 8 after moving and again from the building without moving. Both return at 20. Compare taking an unnecessary detour before capture with remaining stationary. Check whether spare movement provides risk-free scouting or draws overwatch.

**Replacing a capturer.** Destroy a damaged capturer after its first action, then move a fresh foot unit onto the same HQ. Check the replacement requires both actions. Compare with spending support AP to preserve the original capturer and watch for mandatory repair support.

**Surviving damage.** Begin capture at 20 HP. Compare incoming damage of 1, 19 and 20. Only the last destroys the unit and resets progress. Track whether stacked repairs or strong urban cover make a surviving capturer too difficult to dislodge.

**Departure versus undo.** After the first capture action, move off and back, then compare with moving off and undoing. Only undo restores progress. Repeat with a sighting that locks departure. Check opponents see no temporary reset from an undone move.

**Consecutive actions.** Begin at tick 8 and return at tick 20. Compare completing capture, attacking instead, waiting and timing out without acting. Only the first completes capture. Verify the other cases maintain occupation if the unit stays and check whether short group timers lead to unintended resets.

**Pending ownership.** Queue a final capture and switch units. Try targeting an enemy visible only through potential new building sight. Confirm no early vision, then undo and verify AP restoration and no opponent notification. Repeat with End and timeout to verify a single transfer before victory checks. Try picking up the capturer with a lander or destroying it with friendly splash before commitment. Verify neither case transfers ownership.

**Capture alerts under fog.** Commit a hidden first capture at an HQ and a factory. Confirm the owner learns which building is threatened without gaining a direct target or a visible tile for indirect fire. Compare online and shared-screen replay against a third observer. Check what the owner infers from alert timing during hidden turns.

## HQ loss in free-for-all

**Current rule.** Losing the HQ eliminates its owner even with a surviving army. A third player can benefit from a rival’s attack.

**Test.** Have Blue capture Red’s HQ while Red’s main army faces Green. Verify Red is eliminated at commitment and Blue and Green continue. Compare which player benefits and whether early HQ raids dominate.

**Indestructible HQs.** Bombard a defended HQ until the defender dies. Verify the building survives and bombardment alone cannot win through HQ loss. Compare the effort to bring up a foot unit against cutting off production and eliminating remaining forces.

**Third-party elimination.** Blue occupies Red’s only factory while Green destroys Red’s last unit. Verify elimination without HQ capture when recovery requires Blue to withdraw. Repeat with guaranteed production elsewhere. Check whether players exploit another opponent’s attack to force elimination.

**Released factories.** At tick 10 eliminate Red while its tank occupies Green’s factory with 3 ticks frozen. With Green still alive, expect the factory due at 13. Repeat with a hidden tank and ensure no filtered event or last-seen marker discloses its removal to uninvolved observers.

**Concurrent losses.** Blue captures Red’s HQ and destroys Green’s last unit in one group. Red occupies Green’s only funded factory. Verify Green survives when Red is removed, regardless of the order of Blue’s actions. Repeat with an occupier belonging to a surviving fourth player and no other recovery. Green should lose.

**Neutral assets.** Blue captures Red’s HQ while Green has one committed capture action on Red’s factory. Verify the factory becomes inactive and neutral. [Keeping uninterrupted progress](design-decisions.md#capture-progress-ownership-confirmed) lets Green finish on its next activation. Repeat with a timeout without capture, departure and replacement by another foot unit. Each should require a fresh start. Compare a factory already transferred before elimination. Track how often Green gains more from the elimination than Blue.

**Former HQs.** After Blue takes Red’s HQ, have Green capture Red’s former HQ and then Blue’s original HQ. Only the second capture eliminates Blue. Check whether players can identify the decisive objective before committing forces.

**Unspent resources.** Eliminate Red with 100 unspent resources. Compare HQ capture and loss of all units and production. Verify survivors gain zero and hidden balances stay private. Check whether players rush to spend before defeat to influence who wins.

**Committed resources.** [Elimination clears remaining orders without refund](design-decisions.md#orders-on-elimination-confirmed). Give Red 10 available and prepaid orders worth 150 at a separate factory. Capture Red’s original HQ, then repeat with surrender. Expect no inherited order, surviving reservation, late deployment or redistribution. Repeat with the factory also captured in the decisive group. Its orders refund 150 before elimination removes 160 from Red. Verify 150 spent on directly discarded orders versus 0 on refunded ones and the same zero payment to survivors. Check an uninterrupted partial capture survives neutralization.

**Final survivor.** Eliminate the final two armies with one blast and no production. Expect a draw without a decisive HQ capture. Repeat with a third survivor who did not attack. Verify the survivor wins and check whether avoiding combat dominates the endgame.

## Team survival

**Current rule.** One surviving member can win for the team. This allows comebacks but can leave eliminated teammates waiting.

**Test.** In a 2v2 eliminate one player early. Compare a short finish with a successful solo counterattack. Track comeback frequency, eliminated player waiting time and whether targeting one player dominates.

**Individual loss.** Remove one player’s final unit with no production while their teammate retains a funded factory. Verify only the affected player is eliminated. Repeat with guaranteed production for that player.

**Teammate transfers.** [Voluntary support](design-decisions.md#team-resource-transfers-confirmed) can fund a recovery but can also concentrate spending on one front. Blue loses its last unit with 80, a usable factory, a clear exit, a cheapest unit costing 100 and no future income or pending deliveries. Green has 200. With no transfer Blue loses. With 20 already transferred, Blue has 100 and survives, leaving Green 180. Compare a transfer just before losing an HQ with the same balance left unspent. Track how much money escapes elimination and whether teammates routinely fund a single producer.

**Immediate commitment.** [Transfers cannot be undone](design-decisions.md#transfer-commitment-confirmed). With Green at 200 and Blue at 80, submit 20 just before timeout. Verify balances of 180 and 100, no transfer undo and no extra activation. Compare a preview at expiry (200 and 80), a repeated network delivery of the same command and an attempt to spend 200 after sending. Verify no duplicate settlement or overspending. Check that a legal unrelated move remains reversible.

**Rescue window.** [Transfers during existing groups](design-decisions.md#transfer-opportunities-confirmed) favor players with frequent decisions. Give Green a playable tank group at 10, the enemy a lethal attack on Blue’s last unit at 11 and Green’s HQ a turn at 12. Compare sending the needed 20 at 10 with an entirely skipped group at 10. Verify no extra prompt on a skip, no transfer during the attack and no rescue after elimination. Repeat with AI and shared-screen handoff.

**Fee-free transfers.** [Sending costs no AP or fee](design-decisions.md#transfer-cost-confirmed). Send 20 from 200 to a teammate with 80, then send 20 back on a later legal turn. Verify the original balances return, combined funds stay at 280, and AP and cooldowns match a run with no transfers. Verify both players’ earned and spent totals are unchanged.

**Transfer limit.** [One payment per recipient per group](design-decisions.md#transfer-limits-confirmed) prevents repeated tiny gifts but can leave an ally just short. Start Green at 200 available. Reject a 201 attempt, then send 20 to Blue. Switch actors and try another 1 to Blue. Reject it, allow 180 to a different teammate and verify zero remaining. Repeat without the second recipient and top up Blue in a later playable group on the same tick. Check that a hidden opponent cannot change the allowance by splitting a visible group.

**Team visibility.** [Balances during input](design-decisions.md#teammate-financial-visibility-confirmed) help a sender calculate a shortfall but allow spending inferences. Green sees Blue at 80 and sends 20. Verify immediate settlement, no waiting-screen cue and Blue’s private receipt when control returns. A third surviving teammate should see Blue at 100 on their own turn if the funds remain, without transaction details. Compare eliminated, opposing and local observers.

**Loss and takeover.** Repeat the transfer before Green loses its original HQ. Blue keeps the 20. Reverse the HQ loss and check that Blue’s remaining unspent funds disappear with no refund to Green. Replace Green’s controller after sending in a separate trial. Verify the balance and used allowance survive, with no extra transfer or private information for other players.

**Loss of a flank.** Eliminate a teammate holding a bridge beside a factory. Verify the bridge opens immediately, the factory becomes neutral and the ally gains no resources. Compare whether the ally or the attacker can reach the factory first.

**Team tie-break.** Test the last two active members losing all forces and production together. Expect a draw absent decisive HQ capture. Repeat with an earlier HQ capture by an eliminated teammate and verify it gives no advantage at the final check.

## Match length and stalling

**Current rule.** A tick limit is optional and off by default. [Permanent stalemate](design-decisions.md#permanent-stalemate-confirmed) also ends a match with mobile forces when separation is provably permanent and victory impossible. This prevents some endless patrols but uncertain cases can still run indefinitely.

**Test.** Give each side one mobile tank on a separate island, no usable production, no reachable objective and no shot across the channel. Have one player refuse a draw. Expect automatic stalemate with the limit off and with an illustrative limit of 120, without waiting for tick 120. Repeat with an eligible hidden transport, a weapon that can win across the channel or guaranteed production that can restore contact. Expect play to continue with no diagnostic exposing hidden assets. Remove the last crossing option and recheck. Track false draws, delays and countdown leaks.

**Cutoff.** With a limit of 120, compare decisive HQ captures due at 120 and 121. Only the first can win. Put a defender earlier on tick 120 and check normal priority. Repeat with no events between 118 and 122 to verify the draw still applies. At 118 remove the last unit with a viable [recovery after the limit](design-decisions.md#recovery-and-the-tick-limit-confirmed) at 121. Expect survival at 118 and a draw after 120 if still unresolved. Compare deployment at 120, loss of the sole production path at 119 and an uncapped game. No late deployment may run after the draw.

**Repetition.** Repeat a three-cycle patrol with and without a hidden submarine advancing elsewhere. Verify no repetition message reveals differences. Compare time spent in a genuine uncapped loop with the same patrol under a tick limit.

**Negotiated draws.** In a 2v2 after one elimination, collect two approvals and one refusal. Verify play continues. Repeat with all three approving and check that an eliminated player cannot veto. Track whether holdouts or repeated proposals disrupt play.

**Late agreement.** Submit the last approval with a decisive HQ capture pending. Commit the capture and expect victory. Repeat with the capture undone and no other win, expecting a draw. Check manual End and timeout. Watch for players exploiting the interval after agreement.

**Concession at stalemate.** [Accepted decisions precede permanent stalemate](design-decisions.md#victory-timing-confirmed), so conceding can cost a draw. Sink the last transport in a duel that now meets the permanent separation test. With one accepted surrender expect the opponent to win. With only unanimous draw votes expect a negotiated draw. Without either expect permanent stalemate. Repeat on the final tick and check which reason appears in the summary.

## Surrender and competitive balance

**Current rule.** Players can concede in duels and free-for-alls. A well-timed exit can favor another player.

**Test.** In a three-player match surrender while blocking a bridge near two factories. Swap the next two surviving players’ initiative order. Compare who gains the crossing and whether either player receives assets directly.

**Team vote.** With three surviving teammates submit two approvals and a refusal. Verify no surrender. Eliminate the dissenter before resolution and expect the two surviving approvals to suffice. Repeat with a surviving voter changing to refusal before input closes. Expect play to continue. Check whether [retaining current votes](design-decisions.md#voter-eligibility-at-resolution-confirmed) surprises voters after a major loss.

**AI takeover.** Leave a 2v2 with one unit partly spent and another hidden from the enemy. Verify no fresh AP or earlier activation, no extra AI knowledge and no hidden unit disclosure. Compare the departing player’s strength with the replacement to test incentives to leave strategically.

**Replacement votes.** With two humans and one replacement AI, obtain one human approval and one refusal. Verify play continues. Repeat with unanimous human approval. Check that a lone remaining human can concede without being trapped by the replacement.

**Changed controllers.** Replace an approving human before a negotiated draw resolves. Verify the AI inherits no vote and the team surrender exception cannot supply draw consent. Repeat with an eliminated dissenter after a surrender and check that all remaining approvals suffice. Compare private feedback across online and shared-screen play.

**AI-only continuation.** Have both humans on one team leave separately without surrendering. Verify their replacements continue and the other team gets no automatic victory. Track remaining match time and compare with explicit unanimous surrender.

**Concurrent results.** Submit a surrender and unanimous draw during a pending decisive HQ capture. Expect the capture victory when committed. Undo capture and check surrender resolves before the draw. Repeat without a timer and measure delays from withholding End.

**Simultaneous surrender.** [Batching concessions](design-decisions.md#surrender-timing-confirmed) prevents submission order from choosing the winner but can erase the benefit of a successful raid. Have both duelists surrender during the same group, then reverse submission order. Repeat with the last two teams, manual End, timeout and the final tick. Expect a draw each time. In a free-for-all, have Blue capture Red’s HQ while Blue and Green both surrender. Expect a draw after Red’s elimination. Repeat with only Green surrendering and expect Blue to win. Check whether players understand the two separate result checks.

## Post-match statistics

**Current rule.** Shared totals allow comparison but reveal losses concealed during play.

**Test.** Eliminate one player early, then sink a loaded lander unseen by that player. Check that neither the eliminated player nor surviving opponents receive hidden totals during play. At match end compare the shared summary with the event record.

**Casualties.** [Counting individual deaths](design-decisions.md#casualty-totals-confirmed) can credit three kills for a single strike. Sink a lander carrying two passengers by enemy fire, then friendly fire. Expect three losses in both cases and three or zero kills respectively. Repeat with an intact loaded lander removed by HQ loss or surrender. Expect zero for both totals. Check that a casualty immediately followed by elimination counts only once.

**No overall score.** Compare an HQ winner with two kills against a defeated player with ten. Check whether players can explain the result and evaluate support contributions without a composite score or an incentive to farm kills.

**AI takeover.** [Combined statistics](design-decisions.md#shared-post-match-summary-confirmed) preserve one player record but obscure the split. Have a human destroy two enemies, leave and let the replacement destroy three. Expect a single marked row with five. Check that players notice the indicator and understand who contributed. Verify the handoff neither resets nor duplicates other totals.

**Resource earnings.** [Generated income only](design-decisions.md#resources-earned-confirmed) isolates economic output but omits help from teammates. Start at 100, collect 30 from the HQ, receive 40 from an ally and buy then cancel an order for 100. Hand over to AI and collect 20 from a held tile. With no other payments, expect 190 available and 50 earned and 0 spent in one player row. Repeat after elimination and verify previous earnings remain private until match end.

**Net spending.** [Purchases less refunds](design-decisions.md#resources-spent-confirmed) prevent buying and canceling from inflating totals but include undelivered orders at match end. Start with 200, earn 40, send 20 and accept orders for 100 and 50. Cancel the second. Verify 120 available (200 + 40 − 20 − 150 + 50), 40 earned and 100 spent. Repeat with the remaining order refunded on destruction and expect 220 available and 0 spent. Compare elimination without refund and expect 100 spent despite removal of the 120 unspent.

**No placement ranking.** In a four-player free-for-all compare an early attacker with a player who hides until only two remain. Verify neither defeated player receives a higher placement and check whether survival alone still encourages hiding.

**Results by side.** [Shared team results](design-decisions.md#post-match-placement-confirmed) reward team success but an eliminated player may expect a personal loss. Eliminate one teammate before the other wins and verify both receive a win. In a three-player free-for-all eliminate Red by HQ capture, then have both remaining players surrender at the same End. Expect a loss for Red and draws for the other two. Compare simultaneous destruction of both final armies and check that all sides entering that deciding check draw.

**Post-match replay.** Let a submarine evade a scout during a match with an eliminated observer. Verify all-seeing access stays closed until the whole match ends. Compare the scout’s recorded view with the revealed route. Switch back and check for leaked markers or countdowns. Ask whether learning opponents’ routes changes rematch tactics.

## Occupation without capture

**Current rule.** [Enemy occupation](design-decisions.md#building-suspension-during-enemy-occupation-confirmed) suspends building operations without changing ownership. Even a ground unit unable to capture can deny the owner use of a building.

**Ground slot exceptions.** Where placement permits, compare a ground unit with a beached lander or parked aircraft on an enemy building. Only the ground unit suspends operations. Verify the craft still blocks the slot and draws eligible attacks. Check whether players expect automatic suspension or ground repairs. Repeat at a last factory with a separate clear exit, then with a blocked exit under [Round 6 deployment timing](design-decisions.md#deployment-retries-after-groups-confirmed) once Round 7 assigns exits.

**Test.** Park a fast unit on an undefended factory, then withdraw or destroy it. Confirm the building retains its remaining activation delay. Compare the cost of disrupting production with the cost of defending the factory. Watch for repeated occupation that prevents recovery without requiring a capture attempt.

**Interrupted work.** [Occupation preserves both orders](design-decisions.md#production-during-occupation-confirmed). Start an 8-tick order at 12 with a prepaid waiting order. Occupy from 15 to 23 and expect completion at 28. Check 5 ticks of work remain independently of the building cooldown. Undo a withdrawal and verify neither timer advances. Repeat with a finished order and building frozen at zero. Release by a group at 23. If play continues the producer can activate at 23, but deployment retries at 24. Compare with a sole factory where only voluntary enemy withdrawal would allow recovery.

## One currency and production choices

**Current rule.** [One currency](design-decisions.md#one-currency-confirmed) lets players redirect savings to any available purchase. This makes recovery easier to predict but may let a player with an income lead spend every payment on the same dominant unit.

**Test.** Give each side access to two production options. With illustrative prices of 50 and 100, let a player with 100 choose between two cheaper orders over successive opportunities or one expensive order. Change the threat between trials, then give one side an income lead. Track changes in unit mix, whether one purchase dominates and how often the trailing player can recover. Use the [scheduled recovery test](#victory-without-hq-capture) separately for the last-unit check.

## HQ income and recovery

**Current rule.** [HQ income](design-decisions.md#income-sources-confirmed) gives the defender a reason to protect the base even against units that cannot capture. A single raider could cut off the last affordable route back into play.

**Test.** Leave Blue with no units, an operational factory with a clear exit and insufficient funds. With the HQ as the only source and enough future income guaranteed, Blue survives. Have a noncapturing enemy ground unit stay on the HQ through End. If only voluntary withdrawal would restore funding and there is no other recovery, expect elimination for lost production capability. Repeat with an independent controlled site guaranteeing enough income, then with the raider leaving before End. Expect survival in both. Compare how often income denial decides the match before foot units arrive.

## Income and initiative

**Current rule.** [Source activations determine payment timing](design-decisions.md#income-timing-confirmed). A faster actor can disrupt income or miss an opportunity to spend it.

**Test.** At tick 12 give Blue 70, an HQ able to pay 30 and a separate factory offering a purchase for 100. Resolve the HQ payment first, then reverse priority. Only the first order funds that factory opportunity. Replace the factory activation with an enemy move onto the HQ. Compare committed occupation before payment with occupation afterward. With unchanged ownership release the frozen HQ at zero ticks and check for exactly one activation after result checks. Repeat under fog with no early countdown refresh.

**Automatic collection.** [Payment before the skip check](design-decisions.md#automatic-income-confirmed) can enable an action that looked unaffordable. Give a source 30 income and its owner 70. With no available order, verify an automatic skip, a balance of 100 and no handoff for collection. Repeat with an otherwise legal order costing 100 on that source. Expect it to be offered. Decline it and compare End with timeout. Check the balance stays 100 and the payment appears once in the owner's records.

**Cooldown incentive.** [Faster recovery with full payouts](design-decisions.md#income-and-ap-savings-confirmed) rewards restraint but can make passive sites outperform busy ones. For illustration, from tick 12 through 36 inclusive, compare 30 per activation at delays of 12 (90 total) and 6 (150 total). Test deliberate waiting and automatic skips at equal savings. Verify a suspended building receives neither skips nor extra payments. Repeat with Round 7 values and measure how often players forgo useful actions, whether holding more idle sites compounds a lead and how quickly a unitless player can afford recovery.

**Site count.** [Full payments from all sites](design-decisions.md#multiple-income-sites-initial-playtest) may compound a territorial lead. Compare four sites with two at 10 per payment and two activations each, yielding 80 against 40. Give the smaller side four activations per site instead, yielding 80 each. Compare income leads, supply expansion, time to first reinforcement and ability to retake a site. Repeat with more expensive forces tied down as holders.

**Private finances.** [Opponents can infer spending](design-decisions.md#opponent-financial-privacy-confirmed) but may struggle to predict reinforcement timing. Let Blue observe Red’s holder activating on a site worth 20. Compare trials with and without an unseen purchase costing 100 from Red’s available funds. Check that Blue sees the same visible initiative and claim, no transaction feedback and no balance change indicator. Compare logs and local playback. Verify an eliminated observer gains no financial access until the shared post-match totals appear.

## Income buildings and resource tiles

**Current rule.** [Both kinds of site](design-decisions.md#non-hq-income-sites-confirmed) supply the same currency. Different control rules can reward different tactics but may make one kind of site consistently more attractive.

**Test.** Offer two equally distant sites with equal illustrative payouts, one an enemy income building and one a resource tile. A tank can suspend the building at End. Only the same foot unit completing both capture actions can take it. Swap the sites and repeat with each force. Track time to first payment, AP spent, troops committed and whether players understand which sites they control. Check that changing control never adds an extra payment.

**Holding a tile.** [Continued presence](design-decisions.md#resource-tile-control-confirmed) prevents one unit from claiming several sites indefinitely but takes it away from the front. Claim the tile and leave after a payment, then compare staying until the next activation. Verify the first payment stands and an empty tile pays nobody.

**Last holder.** Destroy Blue’s last unit on its only resource tile. Give Blue an operational factory with a clear exit, no other future income or orders and a cheapest unit costing an illustrative 100. Compare balances of 99 and 100. At the result check only the second can fund recovery. Repeat at 99 with guaranteed HQ income of 1 and expect survival.

**Land and water.** [Surface eligibility](design-decisions.md#resource-tile-eligibility-confirmed) lets fleets earn income but may expose a submarine that wants to keep a site. Compare a tank with an aircraft overhead and a ship with an unseen enemy submarine below. Only the tank and ship qualify on their respective surfaces. Have the submarine surface after the ship leaves, claim with sufficient AP, then dive on a later activation. Compare an afloat lander with a beached one. Check for lost income, duplicate payments and any cue revealing a hidden occupant. Where placement permits, repeat under a bridge with a ground unit on the deck.

**Claim commitment.** [Spending AP to claim](design-decisions.md#resource-tile-claim-confirmed) slows early raids but makes a unit on a tile an unreliable indicator of control. Arrive with 0 AP and expect no income. On the next activation make the claim the only available action and verify the unit can act. Compare undo before End, timeout with a submitted claim, and timeout with an unsubmitted preview. Only the submitted claim should commit. Check that a pending claim neither pays nor alerts an opponent.

**Claim cost.** With 2 AP and normal delay 12, compare moving onto the site and claiming for the last AP with claiming in place for both AP at tick 8. Verify both return at 20 and neither can attack after claiming. Undo a reversible claim in each case and check that 1 or 2 AP respectively are restored. Track unnecessary scouting detours and exposure to overwatch before claiming.

**Rotating defenders.** [An uninterrupted claim](design-decisions.md#claim-continuity-confirmed) makes relief costly. Withdraw a damaged tank and replace it in the same group with a tank that has 1 AP left after moving. Compare claiming with attacking. Only claiming restores control at End. Repeat with the original tank moving away and back, then with a valid undo of departure. Only undo restores the old claim. Test a blocked first step against fallback to the origin after entering an occupied transit tile. Verify only the first preserves control. Repeat with a surfaced holder diving, and with a failed dive that leaves it surfaced.

**Starting positions.** [All resource tiles start unclaimed](design-decisions.md#initial-resource-tile-control-confirmed). Start one tank on a site and another one step from an equivalent site. Give both 2 AP and a legal attack. Verify neither receives tile income before claiming and neither can attack and claim on the same activation. Compare the value of holding position with the option to move first.

**Holder speed.** [Holder activations generate payments](design-decisions.md#resource-tile-payments-confirmed), so cheap fast units could dominate the economy. Claim at tick 8 with normal delays of 6 and 12 in separate trials. Wait at each later activation. With the provisional 50% discount, through tick 26 expect five payments (14, 17, 20, 23, 26) versus two (20, 26). Repeat with full AP expenditure and compare income against unit cost and time away from combat.

**Grouped income.** Start two holders together with a balance of 70 and illustrative payments of 10 and 20. Expect 100 before any opening action check even if one skips. Switch repeatedly, undo a legal departure and end by timeout. Expect no further credit. Move the second holder to a later group on the same tick and expect 80 until that group starts, provided control still holds.

**Claim visibility.** [Live enemy claims require detection](design-decisions.md#resource-tile-visibility-confirmed), which may force repeated scouting. If placement permits, view a forest site from beyond adjacency. Compare an empty site, a concealed holder and a holder that left unseen with the same observation history. Expect identical control cues. Move adjacent, verify detection reveals a committed claim, then withdraw. Check the ordinary unit marker carries no claim status. Compare a hidden dive, destruction and departure in live play and shared-screen playback.

## Standing armies without upkeep

**Initial playtest.** [No recurring upkeep](design-decisions.md#upkeep-initial-playtest) keeps recovery predictable but may make holding a large reserve too attractive.

**Test.** Give both sides equal income and accessible production. Start one side with twice as many surviving units, then repeat with extra income sites held by the larger army. Track reserve size, time to replace losses and whether control of the first sites decides the match. Compare mobile pressure with entrenched defense using [free repairs](#free-repairs-and-attrition). Revisit upkeep only after checking how much of the lead comes from faster payments and production capacity.

## Weighted supply

**Initial playtest.** [Building-based capacity and different unit weights](design-decisions.md#supply-budget-initial-playtest) can limit large armies without making every slot favor the strongest unit. Poorly matched weights may leave spare capacity unusable.

**Test.** With starting capacity 24 and 20 in use, compare two units weighing 2 each against one weighing 4. Try a unit weighing 5 despite ample funds. Track unused capacity, force composition and whether cheap fast holders dominate. Repeat with eight players and measure how many groups and handoffs each composition creates.

**Starting budget.** At 24 supply per player, six units at weight 2 and four at weight 3 use 12 + 12 = 24. Compare 80 units across eight players with 192 if each uses 24 units of weight 1. These weights are illustrative. Track input time, handoffs and idle units. Revisit the budget after Round 8 assigns weights.

**Growth ceiling.** Compare equal-income sides with different access to supply buildings, then give the side with more capacity an income lead too. At 192 apply an illustrative bonus of 16 and expect 200 total. Check for excess capacity and measure whether the smaller side can recover. With eight players at 200 each and illustrative weight 2, test up to 800 living units before reservations. Track turn length and time spent waiting.

**Occupation and ownership.** [The bonus follows ownership](design-decisions.md#building-supply-confirmed), so a raid can stop operations while leaving reinforcement capacity intact. Give Blue one +8 building above 24. Occupy it with a tank and expect 32. Begin foot capture, undo the final action and compare with committing it. Only completed capture leaves Blue at 24 and awards the bonus to the new owner. Repeat with destruction or neutralization and verify nobody inherits that bonus. At the ceiling, give a player contributions totaling 184 over the base of 24. Removing 8 should leave 200, removing another 8 should leave 192.

**Transport.** With illustrative weights of 3 for a lander and 2 per passenger, boarding two passengers leaves usage at 7 for the three units together. Unloading changes nothing. Sinking the fully loaded lander frees 7 once. Confirm no change to opponents’ views of hidden cargo.

**Competing producers.** [Reservations at acceptance](design-decisions.md#supply-reservation-confirmed) protect an accepted order but restrict later choices. With 20 of 24 in use, preview weight-4 orders at two producers. Accept the first and verify the second cannot reserve the same 4. Reverse initiative and repeat. Try a rejected order, duplicate submission and timeout. Verify only one reservation. Repeat with a waiting order competing for the last 4.

**Stranded reservations.** [Keeping supply reserved](design-decisions.md#supply-release-confirmed) guarantees space if an exit reopens but can trap a player at the cap. With no living units, fill the budget with orders blocked by enemies. Give the owner enough money and a second operational producer with a clear exit. Check whether the owner can legally release enough supply without help, including when the second producer would otherwise skip. Compare a guaranteed opening, a voluntary enemy withdrawal and permanent obstruction. Verify no living unit credit before deployment, no double charge on deployment and no duplicate release after cancellation or destruction.

**Reduced cap.** [Pausing all deployments](design-decisions.md#over-cap-deployment-confirmed) makes supply raids effective but risks deadlock. Reduce 32 to 24 with 26 in living units and 4 reserved. Verify deployment pauses at 30 and resumes eligibility after losing 6 living supply. A new order weighing 2 still cannot fit. Repeat with no living units and seven accepted orders weighing 4 each across sufficient producers. At 28 reserved, all are blocked. [Canceling one](design-decisions.md#voluntary-order-cancellation-confirmed) leaves 24 even when all seven are finished. Compare cancellation with a guaranteed capacity increase. Check for a way to issue the order when all producers would otherwise skip. Compare no remedy, an enemy-dependent remedy and a scheduled change on the same tick.

**Work above cap.** Active orders with 5 ticks left at 15 finish at 20 even above cap. Restore capacity through a group at 23. Expect eligible deployments at 24, with no immediate action by new units. Repeat with two orders competing for a shared exit, with separate clear exits and with one producer occupied throughout. Verify the occupied one retains 5 ticks of work. Track how often a wave of delayed reinforcements reverses a battle.

**Cancellation-only turns.** [Any operational producer can offer cancellation](design-decisions.md#cancellation-access-confirmed). Leave a unitless player with no free supply and a surviving order at occupied A. At operational B, verify the player can cancel A’s order even if B would otherwise skip. Confirm A stays frozen. Repeat with several producers and decline every time. Track unnecessary handoffs. Do not declare an all-skip stalemate while cancellation is possible. Check elimination and permanent separation independently when no possible cancellation could restore deployment or a path to victory.

**Immediate cancellation.** [Permanent cancellation](design-decisions.md#cancellation-commitment-confirmed) allows a same-group replacement but risks losing nearly finished orders by mistake. With 24 of 24 committed, preview removing a 4-supply order. Compare expiry before submission with expiry just after acceptance. Expect 24 and 20 committed respectively. In a third trial replace it immediately with a legal 4-supply order. Expect 24 committed, no restoration of the old order, no duplicate refund and no intermediate victory check. Repeat with a tank holding its last AP. [Zero AP cancellation](design-decisions.md#cancellation-ap-cost-confirmed) should leave its attack available and give identical recovery to the same attack without cancellation.

## Prepaid production

**Current rule.** [Full payment on acceptance](design-decisions.md#production-payment-confirmed) guarantees funding but ties up money during delays.

**Test.** With 150 available and sufficient supply, accept an order costing 100. Try spending or transferring 51 afterward. Verify only 50 remains. Repeat with insufficient supply and with only 99 available. Both failed orders should leave balances and supply unchanged. Compare manual End, timeout after acceptance and duplicate delivery of the same command. Expect one charge, one reservation and no second payment after income is cut off. Track missed purchases caused by funds tied up at blocked exits.

**Order commitment.** [No purchase undo](design-decisions.md#production-order-commitment-confirmed) can cost time even with a full refund. Compare closing a preview with accepting a 100-cost order weighing 4 and canceling it before End. Verify only the second uses cancellation rules, [the 1 AP spent](design-decisions.md#production-purchase-ap-confirmed) stays spent and the 4 supply is released once. Check whether the preview made the consequences clear. With an illustrative 2 AP producer, buy and cancel twice if otherwise legal. Verify the money and supply are restored, AP is zero and a third purchase cannot execute.

**Full refunds.** [Voluntary cancellation returns the prepaid price](design-decisions.md#voluntary-refunds-confirmed) but can encourage speculative orders. Spend 100 from 150 and cancel while waiting, immediately after starting, midway and while blocked after completion in separate trials. Expect 150 each time and no preserved progress. Repeat purchase and cancellation as often as legal. Check for inflated totals, duplicated supply and timer abuse. Try sending the refunded money to a teammate before HQ loss. Compare with an occupied producer whose surviving order can be canceled through another group.

**Purchase timing.** [Only the producer can take an order on its own activation](design-decisions.md#production-purchase-timing-confirmed). Cancel in a tank group at 8 and try replacing the order immediately at a factory due at 12. Expect the refund at 8 and no purchase before 12. Repeat with occupation at 10 and release at 18 under unchanged ownership. Expect the next opportunity at 20. Compare income before and after the factory at the same tick in the [initiative test](#income-and-initiative).

**Two slots.** [A single waiting order](design-decisions.md#production-capacity-initial-playtest) lets players plan ahead but ties up funds and supply. From 150 funds and 6 supply free, accept orders costing 100 and 50 with weights 4 and 2 using 2 AP. Verify zero remaining in all three. Give the producer another turn with the slots still full and enough resources for a third purchase. Reject the third order without charging. Cancel only the waiting order, verify 50 and 2 returned and confirm the first order keeps its progress.

**Blocked queue.** [The active slot stays occupied](design-decisions.md#queue-advancement-confirmed) when a finished unit cannot deploy. Finish at tick 20 and allow deployment at 24. Compare canceling at 22. The waiting order becomes active at 24 or 22 respectively, with no credit for waiting. Check AP, funds, reservations and a single promotion. Repeat with a second unit that could use a different exit and test whether players recognize the option to cancel. During occupation, cancel the first elsewhere and verify the suspended building gains no progress.

**Build time.** [Elapsed operational ticks](design-decisions.md#production-duration-confirmed) keep production predictable but add a second countdown. Start an 8-tick order at 12. Compare the producer next activating at 18 and at 24. Verify both completions at 20, including with a long real-time pause during a group. Try intervening at 19 and 20 and ask players to distinguish completion from deployment.

**Automatic deployment.** [Deploying in the completion batch](design-decisions.md#automatic-deployment-confirmed) can expose a new unit before its owner can act. Complete at 20 with a legal exit, an enemy due to move there at 20 and the producer due at 24. Verify the unit is present for the batch result check and occupies the exit before the enemy acts. With normal delay 12, expect first activation at 32 if it survives. Repeat with the exit already blocked. Expect an undelivered order holding its slot and supply, with no living unit added. Deploy the waiting unit at 30 and expect its [first activation at 42](design-decisions.md#newly-produced-units-confirmed). Repeat with a deliberate blockade lasting beyond tick 32. Verify the full 12 ticks remain after deployment and track whether the added exposure makes recovery impractical.

**Retry after a group.** [Next-tick deployment](design-decisions.md#deployment-retries-after-groups-confirmed) leaves a window for an opponent to block again. Vacate the only exit at 24 and expect deployment at 25 even with no groups due. Compare undo, timeout, reoccupation later at 24 and cancellation of the waiting deployment. Verify no premature unit, no duplicate payment or reservation release, and no deployment at 25 with a limit of 24. Repeat by freeing supply or releasing a suspended building instead of clearing a tile.

**Shared exit.** [Oldest completion wins](design-decisions.md#contested-deployment-confirmed), reducing repeated displacement by newer orders. Give two producers a single shared exit available at 25 after completions at 20 and 24. Expect the first to deploy regardless of producer speed. Verify the other keeps its place against a new completion at 30. Repeat with equal completion ticks, reversed event order and an unrelated hidden producer. Verify stable seeded priority, unchanged visibility, no hidden identity in failure notices and one result check after the batch.

**Competing recoveries.** [Do not predict an elimination from a future contest](design-decisions.md#recovery-at-a-shared-exit-confirmed). Leave Blue and Red unitless with two orders due at 20 and one open exit at 18. Give the winner a path to victory after deployment. Expect both to survive at 18. If Blue wins the exit and only Blue can voluntarily reopen it, Red loses at the batch check absent any alternative. Repeat with a hidden order and a voluntary cancellation before 20. Check that no premature result reveals a hidden competitor.

**Capture with a full queue.** [Capture removes both orders](design-decisions.md#orders-on-capture-confirmed). Give Red capacity 32 from a base of 24 and an illustrative +8 factory. Use 24 living supply and reserve 4 for a finished order plus 2 for a waiting one. Compare undoing Blue’s final capture action (30 of 32 still committed) with End or timeout (24 of 24). Check that Blue receives no units, private order information or reservations. Verify no transient queue promotion or intermediate victory check.

**Capture refunds.** Leave Red with 10, no units and another operational factory with a clear exit and a 150-cost unit that fits. Remove two orders costing 100 and 50 by capture. Expect 160 available before checking recovery, the same as if Red had canceled both. Repeat with Red losing its last unit during the capture group and no other recovery path and with a simultaneous original HQ loss in a free-for-all. Verify elimination where applicable, no transfer window and no duplicate refund.

**Destruction refunds.** [Destroyed producers refund undelivered orders](design-decisions.md#orders-on-destruction-confirmed). Destroy a producer before a 100-cost order deploys with a 50-cost order waiting. Expect 150 returned. Repeat after deployment when only the promoted 50-cost order remains. Expect 50 even if the deployed unit also dies. Compare an earlier voluntary cancellation and check for no second payment or transfer of hidden details.

## Opening funds and income

**Deferred to Round 8.** Review [the opening balance](design-decisions.md#starting-funds-deferred-to-round-8) and [all income amounts](design-decisions.md#income-amounts-deferred-to-round-8) with unit prices and actual source cooldowns.

**Test.** With an illustrative price of 100, compare starting balances of 100, 200 and 300. Give a producer 2 AP and sufficient supply. Before income, the balances fund one, two and two immediate orders respectively given two slots, leaving 0, 0 and 100. Repeat with an earlier HQ payment, then with two teammates concentrating funds. Track time to first deployment, opening variety and uncontested rushes. Replace the examples with Round 8 prices before testing.

**Recovery pace.** Starting from zero, four illustrative payments of 25 fund a 100-cost order. With the first payment at 12 and a delay of 12, expect ticks 12, 24, 36 and 48. With delay 6 after the same first payment, expect 12, 18, 24 and 30. Compare when a producer can actually place the order under each initiative sequence, then repeat using the chosen HQ, income building and resource tile payouts.

**Match setup.** [One starting amount](design-decisions.md#economy-settings-initial-playtest) keeps openings symmetric but offers no individual economic handicap. Compare two opening balances on the same 2v2 map. Check that all four players independently receive the chosen amount once. Keep the same income sources and actions and verify later payouts match. Compare opening rushes and how quickly transfers concentrate funds.

**Comeback without a bonus.** [Use existing recovery options](design-decisions.md#comeback-assistance-initial-playtest). Blue loses its last unit with 60 available, an operational producer and two guaranteed HQ payments of 20 needed to reach 100. Verify no emergency payment, no early elimination and no future tile income without a holder. Compare the first possible deployment and activation with an enemy’s second HQ capture action. Repeat after voluntary cancellation frees the required 40 and with an earlier teammate transfer. Track how often a legal recovery is too late to matter and whether sacrificing a stranded unit ever improves the player’s financial position.
