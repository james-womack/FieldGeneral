# Field General design decisions

Only confirmed requirements and explicit decisions guide implementation. The README describes prototype ideas. No gameplay implementation is authorized during clarification.

## Review checkpoint — 2026-12-20

**Round 6 scheduled questions complete. Paused before the Round 6 consistency audit.** Decisions 6.1–6.61 are recorded, including revision 6.26a and explicit deferrals. No scheduled question remains. The audit and Round 7 have not started. Allow a model switch. When asked to resume the audit, start at the [Round 6 summary and audit handoff](#round-6-summary-and-audit-handoff) and compare with Rounds 1–5 and the combined audit.

The two revisions to carry forward are [building-based supply growth](#supply-budget-initial-playtest) in 6.26a and [full first activation delay from actual deployment](#newly-produced-units-confirmed) in 6.42. [Income amounts](#income-amounts-deferred-to-round-8) and [starting funds](#starting-funds-deferred-to-round-8) await Round 8.

Use the [Round 6 roadmap](PLANNING_ROADMAP.md#round-6--economy-and-resources) and [gameplay callbacks](GAMEPLAY_CALLBACKS.md#one-currency-and-production-choices) alongside the confirmed rules. Preserve provisional values and deferred dependencies. No implementation or playtesting has been performed during this review.

Rounds 4 and 5 scheduled questions and the [combined audit](#combined-audit-of-rounds-4-and-5) against Rounds 1–3 are complete. A1–A16 resolved, including all subquestions. A17 corrected documentation. P1–P2 remain for playtesting. No questions from that audit remain open.

Use one selection dialog at a time. Give a recommendation, example and tradeoff, allow custom answers and revisions, and wait without a deadline. Save each answer in the affected rules, refresh this checkpoint and the roadmap, and update the relevant callback. On stop, save and summarize.

Use the [planning roadmap](PLANNING_ROADMAP.md) for the remaining checklist and review order. Update this checkpoint as decisions are made.

Whenever a gameplay decision trades one rule or player expectation against another, add or update an entry in [Gameplay callbacks](GAMEPLAY_CALLBACKS.md) for review after playtesting. Keep the confirmed rule here.

- [Unit activation](#round-1--unit-activation) covers AP, movement, contact and recovery. The roster's AP assignments are playtest estimates.
- [Scheduling](#round-2--scheduling) covers speed, rounding, first activations, ties and stalemates. Base cooldown values remain open.
- [Fog of war](#round-3--fog-of-war-and-initiative-visibility) covers last-seen markers. It also covers overwatch, countdown privacy and multiplayer handoffs.

## Confirmed timeline requirements

- Units and buildings share a chronological schedule. Each has speed, cooldown and a next activation. Faster actors activate more often, all else being equal.
- Automatically skip actors with no apparent meaningful legal actions at activation start. [Grouped units start together](#group-activation-start-confirmed). Briefly highlight the skip in yellow for the owner alone.
- Undiscovered enemies never appear in the forecast. Their activations can preempt the next visible actor. Keep hidden information out of UI, timestamps and events.
- Plan for deterministic simulation, AI and multiplayer with up to eight players from the first prototype.

## Round 1 — Unit activation

### Confirmed

Each unit receives 1–3 action points (AP) per activation. Unspent AP shortens the cooldown before its next activation, including when it neither moves nor attacks. Building AP budgets remain undecided. [Income sources also benefit from saving AP](#income-and-ap-savings-confirmed). This supersedes the README's proposed fixed sequence for units.

Each activation starts with the unit's normal AP budget. Unspent AP reduces cooldown only and never carries over, including after a voluntary wait or automatic skip.

Choosing Wait before acting or ending early after an action costs 0 AP. All remaining AP counts toward recovery. For example, a unit with 2 AP and a normal 12-tick delay can move once and end with 1 AP left, returning in 9 ticks.

- Standard activities, including moving and attacking, cost 1 AP each. Special abilities may cost more.
- An attack costs exactly 1 AP and immediately ends the acting unit's activation. Apply the cooldown reduction using the AP remaining after paying for the attack. The unit cannot move or act again until its next activation. [Executed attacks are permanent](#attack-commitment-confirmed).

| Starting AP | Sequence | AP left for recovery |
| --- | --- | --- |
| 3 | Attack | 2 |
| 3 | Move, then attack | 1 |
| 2 | Move, then attack | 0 |
| 1 | Attack | 0 |

### Initial AP assignments for playtesting

These values are design estimates. Upgrades retain their starting budget so an upgrade does not automatically grant extra actions and faster recovery.

| Domain | 1 AP | 2 AP | 3 AP |
| --- | --- | --- | --- |
| Ground | Artillery, Howitzer, L2L Rockets, Long-range L2L Rockets | Infantry, Machine Gunner, Rocket Man, Sniper, Tank, Battle Tank, Anti-Air Machine Gunner, SAM | — |
| Sea | Battleship, Carrier | Submarine, Missile Submarine, Cruiser, Battle Cruiser | Gun Boat, Destroyer |
| Air | — | Bomber, Strategic Bomber, AWACS, Electronic Warfare Platform | Fighter, Stealth Fighter |

### Movement and UI (confirmed)

Units may move repeatedly before attacking. Each move costs 1 AP. All moves in an activation share one terrain-adjusted movement allowance. Spending more AP never resets that allowance.

Before the second and each subsequent move, show the proposed move's AP cost, total movement AP including that move, and AP remaining afterward. No extra confirmation is required. Use only information visible to the player for the preview.

For example, a fighter starts with 3 AP and 6 movement points on open ground. After moving 4 tiles it has 2 AP and 2 movement points left. Previewing another 2 tiles should show that this move costs 1 AP, bringing movement to 2 AP total and leaving 1 AP for an attack. A destination 3 tiles away is out of reach even with AP remaining.

### Hidden blockers (confirmed)

If a hidden unit blocks a route, stop on the last legal tile and end the current move. Charge 1 AP total for the move, even if the first tile is blocked. Deduct movement distance only for tiles entered. With AP left, the unit may start another move using its remaining movement allowance, make a legal attack, use a legal ability or end early for cooldown recovery. An attack still ends the activation.

If the first step is blocked, a unit starting with 1 AP stays in place and ends its activation with no AP left for a cooldown reduction. A unit starting with 2 AP retains 1 AP and its full movement allowance.

Direct contact reveals the blocking enemy to the moving player even when terrain would normally conceal it. Apply the five-second sighting pause, show the spotting alert on the enemy and permanently lock the move, including when the first step is blocked or the move spends the last AP. The blocked move ends on the last legal tile. Resume normal visibility after the alert. If the enemy disappears, apply the usual last-seen marker and forecast rules.

For example, a tank with 2 AP and 6 movement points travels two open tiles before a hidden unit blocks the third. It has 1 AP and 4 movement points left. It can reroute up to four open tiles or spend its last AP on a legal attack. It cannot do both.

### Spotting enemies during movement (confirmed)

Check for newly visible enemies at each step along the route. At the first step where an enemy becomes visible, pause movement and the turn timer for five seconds, show an alert on each spotted unit and lock the move. Even a sighting that lasts only one step locks the move permanently.

The pause is automatic. Show the spotted enemies without a Stop or Continue prompt. After five seconds, resume the turn timer and automatically follow the original route if clear. The player cannot stop or reroute during the pause. Continuing consumes movement allowance normally and costs no additional AP, even if the unit spent its last AP to begin the move. A blocker still ends the move.

Pause once per step that reveals one or more enemies for the first time during that move. Simultaneous sightings share a single five-second pause. A later step revealing another new enemy starts a fresh five-second pause. Seeing the same enemy again after losing sight of it does not trigger another pause during that move.

For example, a 1 AP unit spots two enemies on the second step of a six-tile move. The clock pauses for five seconds. Spotting a third enemy on step four pauses it for another five seconds, even with no AP left. The two pauses add ten seconds of real time without spending any of the turn budget. The unit cannot reroute this activation.

### Sightings during transitions (confirmed)

Check for new sightings by the acting side on takeoff, touchdown, diving, surfacing and successful unloading, even without a horizontal step. Apply the ordinary five-second sighting and timer pause and permanently lock the action. Simultaneous sightings share one pause. If overwatch fires at that transition, its longer pause replaces the sighting pause. A transition within a move shares the move's sighting history and locks the entire move. These alerts do not add overwatch triggers.

### Action rollback and sighting alerts (confirmed)

Players can freely edit or cancel a route during preview. Starting movement spends 1 AP without a separate confirmation. Unless an action has an explicit commitment rule, it can be undone if it did not affect another unit and no sighting locked it. Undoing an eligible move restores the starting tile, AP and movement allowance from immediately before that move.

The sighting lock applies to the entire move, including steps taken before the sighting. The lock persists after automatic continuation, loss of sight and switching units. A sighting never refunds AP.

Independent actions by different units in the same group can be undone in either order. If F1 moves and F2 moves elsewhere independently, undoing F1 restores only F1's state and leaves F2's move intact. If F2 moved onto F1's original tile, F1's move cannot be undone while F2's dependent move stands.

### Undo dependencies (confirmed)

When an action becomes permanent, lock only earlier actions it depends on, including dependencies of those actions. An undo cannot invalidate the action, change its cost or alter its effects. Check required position, passage, vacancy, vision, AP and affected participants. Keep independent actions reversible under the normal rules. A reversible dependency only prevents undo while it stands.

For example, if a scout's move supplies the only vision for a shot, firing locks that move. An ally cannot undo a move that kept it out of the resolved blast and return unharmed. A third unit's unrelated move remains reversible. Apply the same principle to overwatch, repairs, sonar, transfers and other permanent effects. A pending capture or stance can still be undone before a permanent action depends on it.

Determine the available undo choices and explanations without disclosing hidden information. The same apparent action and visible outcome must give the same controls whether concealed targets are present or absent. Use the known action footprint and requirements, never a secret hit or casualty, to establish these dependencies.

### Attack commitment (confirmed)

Attack previews are free and cancelable. Every executed attack is immediately irreversible, including an attack on empty ground or one that deals zero damage. A unit making an attack during its activation spends 1 AP and ends that activation regardless of the result. Overwatch still spends its reaction under its own rules. Switching units, End and timeout never refund or repeat an executed attack.

### End, undo and the turn timer (confirmed)

Use one real-time turn timer for the group. Moving, switching units and undoing actions all use the same time budget. Running out of actions does not pause or reset the timer. Multiplayer settings allow disabling the timer or changing its values. The timer is independent of simulation ticks.

An uneventful move remains eligible for undo until the player selects **End** or the turn timer expires, whichever comes first. Spending the last AP does not close the undo window, even for the last unit in the group. Sighting, contact and dependency rules still apply. **End** commits the group's remaining reversible actions. With the timer disabled, the player selects **End** to commit.

At expiry close input immediately, including undo, switching and follow-up orders. Finish any already accepted action on the same simulation tick, including sightings, blockers, automatic continuation, reactions and destruction. Keep the normal timer pauses. Once expired, the clock stays at zero. Apply **End** exactly once after the action resolves, or immediately if none is underway. An unsubmitted preview never executes.

For example, infantry that survive a last-second move onto a factory occupy it at the resulting End. They cannot start capture after expiry. If overwatch kills them en route, they never occupy it.

Timeout applies **End** exactly once. Calculate normal cooldown recovery separately for each unit using its own remaining AP. For example, three units with 2 starting AP and a normal delay of 12 ticks finish with 0, 1 and 2 AP left. Both manual End and timeout must schedule them 12, 9 and 6 ticks later, respectively.

    Default turn seconds = 60 + 60 × (unit count − 1) × 0.5

Using the active group's units for illustration, the first unit gets 60 seconds and each additional unit adds 30 seconds to the shared budget.

| Units | 1 | 2 | 3 | 4 | 8 |
| --- | --- | --- | --- | --- | --- |
| Turn seconds | 60 | 90 | 120 | 150 | 270 |

For example, if a two-unit group finishes its last move after 85 seconds, the player has 5 seconds left to undo. Undoing the move restores the unit’s AP and movement allowance while the same clock continues to run.

### Cooldown reduction (confirmed)

Scale the cooldown discount by the fraction of starting AP left at the end of the activation. Saving all AP gives every unit the same maximum percentage discount. Spending all AP gives no discount.

    Discount = 50% × (remaining AP / starting AP)

The agreed maximum for initial playtesting is 50%. With a normal delay of 12 ticks, voluntarily saving all AP gives a 6-tick delay. Attacking immediately costs 1 AP and gives delays of 12, 9 and 8 ticks for units starting with 1, 2 and 3 AP respectively.

At [group activation start](#group-activation-start-confirmed), evaluate each unit's meaningful actions once using only information available to its owner. Exclude Wait from this check. If none appear possible, automatically skip with all AP unspent. Apply the same 50% cooldown reduction as voluntary waiting. A unit with a normal 12-tick delay retries in 6 ticks. Only its owner sees the brief yellow highlight.

### Attack frequency check

At speed 100 and an illustrative base cooldown of 12, all three units first activate at tick 12. Assume each always has a legal target and attacks immediately. Count attacks from tick 12 through tick 83, a 72-tick window covering whole cycles for all three delays.

| Starting AP | Delay after attacking | Attack ticks | Attacks |
| --- | --- | --- | --- |
| 1 | 12 | 12, 24, 36, 48, 60, 72 | 6 |
| 2 | 9 | 12, 21, 30, 39, 48, 57, 66, 75 | 8 |
| 3 | 8 | 12, 20, 28, 36, 44, 52, 60, 68, 76 | 9 |

The 3 AP unit attacks 50% more often than the 1 AP unit in this scenario. Spending all AP before recovery brings every delay back to 12 ticks. Use both cases when playtesting the roster.

## Round 2 — Scheduling

### Speed scaling (confirmed)

Activation frequency scales proportionally with speed before rounding. At speed 100, spending all AP gives the base cooldown. Apply the AP discount and speed scaling together.

    Unrounded delay = base cooldown × (100 / speed) × (1 − 0.5 × remaining AP / starting AP)

With a base cooldown of 12 ticks, spending all AP gives delays of 12, 8 and 6 ticks at speeds 100, 150 and 200 respectively. A speed 150 unit that saves half its AP returns in 6 ticks.

### Tick rounding (confirmed)

Round up once after combining speed and AP savings. Enforce a minimum delay of one tick. Discard any fractional remainder. Base cooldown values remain open.

    Delay in ticks = max(1, ceil(unrounded delay))

For example, with base cooldown 10, speed 120 and 1 of 2 AP saved, the combined delay is 6.25 ticks. Schedule the next activation 7 ticks later.

### First activation at match start (confirmed)

Schedule each starting unit and building from tick 0 using its normal speed-adjusted cooldown without an AP discount.

    First activation tick = max(1, ceil(base cooldown × 100 / speed))

An actor first due at tick 6 can act again at tick 12 before another actor first due at tick 14. There is no opening round.

### Newly produced units (confirmed)

Start the full speed-adjusted delay at [actual deployment](#automatic-deployment-confirmed). No AP discount applies to this first delay. A unit that finishes and deploys at tick 20 with normal delay 12 first activates at 32. If blocked until deployment at 30, it first activates at 42. This Round 6 revision supersedes starting the countdown at production completion.

### Scheduled events before activations (confirmed)

When entering a tick, resolve all simultaneous scheduled events independent of actor activations together before the first group. If there are such events, check victory once after the whole batch, even on a tick with no groups. Do not check between individual effects in that batch. A decided match ends immediately. Otherwise use normal initiative for units and buildings, with a separate victory check after each group. This order also applies on the final tick.

A scheduled delivery due at the same tick as an enemy move resolves before that move. A factory taking an action on its own activation remains subject to ordinary priority. [Recurring income](#income-timing-confirmed) follows source initiative. [Production completions](#production-duration-confirmed) belong to the independent event batch. [Eligible deployment](#automatic-deployment-confirmed) uses [conditions after the other independent changes](#deployment-within-a-batch-confirmed) in that same batch.

### Same-tick priority (confirmed)

Resolve earlier ticks first. For units and buildings due at the same tick, higher speed determines the default order, including hidden actors. A player may choose which of their units acts first within a same-tick group. Only when both tick and speed match, derive each actor's tie priority independently from the match seed, scheduled tick and stable actor ID. Identical inputs must reproduce the same order. Tie priority can change across ticks, but alternation is not guaranteed.

Test that adding a hidden actor to a tie leaves the relative order of visible actors unchanged. If Blue precedes Green, a hidden Red actor can act between them without reversing their order or appearing in their forecasts.

### Permanent stalemate (confirmed)

Check victory conditions first. At group end follow the [result order](#victory-timing-confirmed), including surrenders and negotiated draws before stalemate. If the match remains unresolved, either of these conditions establishes permanent stalemate.

- Every actor must automatically skip and no future event can make a meaningful action possible. Future income that enables production or a pending unit that can act after deployment defeats this test.
- The opposing sides are provably permanently separated and no side can possibly win through gameplay, even though some actors can still act. Consider all survivors, hidden assets, reachable objectives, attacks across gaps, transport, production and future events. If either permanence or impossibility is uncertain, this test fails.

For example, two isolated tanks can patrol their own islands forever. With no way to cross, attack across the gap, capture, produce or otherwise win, declare a draw even with the tick limit disabled. A hidden lander that can reconnect the fronts prevents this conclusion. Preserve fog during evaluation. Voluntary waiting, repetition and elapsed time alone never establish stalemate.

### Example to test

Compare previews of the same route with and without an undiscovered blocker. They must match. Canceling a preview costs no AP. Undoing an uneventful move restores the exact pre-move state. Verify that the move stays locked after automatic continuation and that a clear route completes without player input. A concealed enemy blocking the first step must trigger the alert and lock undo even if it immediately disappears afterward.

## Round 3 — Fog of war and initiative visibility

### Losing sight of an enemy (confirmed)

When a previously visible enemy disappears into fog, immediately remove its entry from the observing player's forecast. Leave a static last-seen marker on the map at the last tile where that player saw the enemy. Hidden movement, activations and destruction must never update the marker or reveal the enemy's schedule.

Clear the marker when the observer spots that same enemy again or can confirm its absence from the marked tile. Seeing the terrain alone is insufficient if the enemy could remain concealed there. For example, if the observer can see a forest tile but cannot detect a unit hiding in it, keep the marker.

### Initiative timeline (confirmed)

Show activation order only in the timeline. Keep numbers off the timeline itself. Hovering over any visible unit, including an enemy, shows only two labeled numbers, such as **Remaining 4 ticks** and **Speed 100**. Omit bars and tick segments. When a unit disappears into fog, dismiss its tooltip along with its entry.

### Countdown privacy under fog (confirmed)

For each observer, freeze remaining-tick values throughout hidden activations. Refresh them together when the next activation visible to that observer begins. Opening or reopening a tooltip during a hidden turn must show the same frozen value. If a unit disappears, remove its entry and tooltip immediately.

For example, at visible tick 6 a tank due at tick 12 shows 6 ticks remaining. A hidden activation at tick 9 must never make it display 3. At the next visible activation at tick 12, it shows 0. Compare against a match with no hidden activation and verify that the displayed countdowns follow the same sequence.

### Inference from visible initiative (confirmed)

At normal refreshes keep the accurate visible order and remaining ticks even if an unseen action changed a visible actor's recovery. Opponents may infer AP expenditure from timing. Give no separate cue, AP breakdown, explanation or replay event for the hidden action. Never add hidden actors or refresh early because of a secret event.

For example, a visible stationary lander with 2 AP and a normal 12-tick delay returns in 6 ticks after waiting or 9 after paying for an unseen pickup. Its order relative to a unit due in 8 ticks changes. Neither forecast displays passengers or their delays.

### Online waiting indicator (confirmed)

Show the same neutral **Waiting** indicator between all turns. Keep it steady across consecutive hidden activations. Do not identify hidden players, show their turn timers or restart the indicator for each hidden actor. Accept that the length of the wait may suggest hidden activity.

### Same-tick groups and player choice (confirmed)

Group consecutive visible units only when they share both an activation tick and a controlling player. At tick 8, show two Red units followed by a Green unit as `[Red 1 Red 2] → [Green 1]` even if both players are enemies. This makes the handoff visible. Keep each unit individually hoverable. A player may choose either of their grouped units to act first, even if one is slower. Each unit retains its own AP and movement allowance. Record the chosen unit for deterministic replay.

For example, F1 (speed 150) and F2 (speed 100) are due at tick 8. F3 is due at tick 10. Show `[F1 F2] → [F3]`. The player may start with F2. F3 cannot join the tick 8 group. Revealing E4 at tick 9 changes the display to `[F1 F2] → [E4] → [F3]` without splitting the pair.

Preserve speed order across visible opponents. If E1 (speed 125) is also due at tick 8, show `[F1] → [E1] → [F2]`. F2 cannot jump ahead of visible E1.

### Group activation start (confirmed)

All units in the acting group start together before any selection or action. This includes units the player never selects. A unit due in a later group on the same tick has not started. Revealing an intervening enemy during the group does not split the group or restart anyone.

Give each member its normal budget, expire old overwatch and lift any reboarding wait. Credit [all eligible holder payments](#resource-tile-payments-confirmed) once. Then check each member once on the same opening position for apparent meaningful actions, including legal capture or boarding. A skipped unit cannot act again until its next activation, even if an ally later frees its only reachable stopping tile. Other members can still act on it where legal. If all members skip, close the group automatically with normal group-end checks, without waiting for input.

### Switching units (confirmed)

Players may switch among eligible units in the same group between completed actions. F1 may move, F2 may act, then F1 may attack with its remaining AP. Switching preserves each unit's AP and remaining movement allowance. An attack still ends that unit's activation. Finish the current move, including any sighting pauses, before switching.

### Simulation time and command timing (confirmed)

The game schedules when a unit becomes eligible to act. Only the player controlling the active group may issue gameplay commands. Actor orders require an actor currently allowed to act. [Teammate transfers](#transfer-opportunities-confirmed) and [production cancellations](#cancellation-access-confirmed) are player commands with separate skip rules. Other players cannot move, attack or queue orders for automatic execution on a future turn. The same restriction applies to AI.

Simulation time stays on the group's tick until the group ends. Movement, switching, undo and real-time delays never bring a later activation forward. For example, while Blue acts at tick 8, Red being due at tick 9 means only that Red will be eligible then. After Blue finishes, resolve any remaining tick 8 activations before advancing to tick 9. Red chooses its actions when it gains control.

### Deliberate overwatch (confirmed)

Only designated units can enter overwatch. The player deliberately spends AP during that unit's own activation to establish a defensive stance. When its conditions are met during an opponent's turn, the game resolves the reaction automatically without handing control to the defending player or advancing the simulation tick. The defender cannot issue new orders during the reaction.

Entering overwatch requires at least 1 AP and consumes all remaining AP. The unit has no AP left for cooldown recovery. A 3 AP unit that moves once commits 2 AP. If it moves twice, it commits 1 AP. A unit at 0 AP cannot enter overwatch.

Standard overwatch covers all directions within the unit’s normal attack range. Apply its usual targeting and visibility rules. The player does not choose a facing or a zone.

By default, the defender must detect the moving target itself. A scout spotting an otherwise legal target beyond the defender’s sight does not trigger standard overwatch. During roster review, explicitly identify any indirect-fire units allowed to use another unit’s spotting.

Until **End** or timeout, only the owner sees the pending stance. The owner can switch units, return and undo the stance to recover exactly the AP committed. At **End** or timeout, commit the stance and apply normal visibility to its icon and coverage.

Show a small overwatch icon on a visible enemy while its stance is armed. Show covered tiles only when inspecting that unit. Build this preview using only information available to the inspecting player. Hidden blockers must never change the preview. Clear the icon and overlay when the stance ends or the enemy leaves sight.

Standard overwatch triggers on movement, including the specified checks for takeoff, touchdown and successful unloading. Check each step as the enemy enters a tile. Fire on the first step where the moving enemy is visible, in range and a legal target for the defending unit. A step within coverage counts even if the enemy started inside it. Standing still, attacking in place, boarding, diving, surfacing or merely becoming visible does not trigger fire.

Standard overwatch fires once total per stance. The first qualifying shot ends overwatch as soon as it fires, regardless of the outcome. Further steps, additional moves and other enemies cannot trigger another shot from that stance. If unused, the stance expires at the start of the defending unit’s next activation unless [boarding cancels it earlier](#passenger-overwatch-cancellation-confirmed). Renewing it requires spending AP again.

If multiple defenders qualify on the same step, resolve their shots one at a time in descending speed order. Break equal speeds using the existing seeded priority at the current simulation tick. Recheck the target before each shot. If the first shot destroys the target, later defenders keep their shots and remain concealed if unseen.

When overwatch fires, reveal the defender to the moving player and show the attack animation and its result, including damage taken. Pause movement and the turn timer for 7–10 seconds for the first shot on a step, based on that shot’s attack animation. Include the animation within the pause. Add 2 seconds for each additional shot actually fired on that step. Show attacks in resolution order. Three shots take 11–14 seconds. If the first shot destroys the target, the pause stays at 7–10 seconds. This longer pause replaces the ordinary five-second sighting pause on that step. Afterward, resume normal visibility and apply the usual last-seen rules.

If the moving unit survives and the route remains clear, it automatically continues the original move at no additional AP cost. The defender has spent its shot, so the [existing undo rule](#action-rollback-and-sighting-alerts-confirmed) applies as soon as it fires.

Define shared rules first. During roster review, decide eligibility for each unit and consider whether committing more AP unlocks stronger overwatch for that unit. No unit or enhanced effect has been selected yet.

### Hidden enemies within a group (confirmed)

If a hidden enemy's default position falls between two units in the same player's visible same-tick group, let the player finish the group first. The enemy waits until the group ends, still on the same tick. The forecast, unit selection, switching and undo options must match the case where the hidden enemy is absent.

For example, at tick 8 with F1 (150), hidden E1 (125) and F2 (100), show `[F1 F2]`. The player can start with F2. After **End** or timeout, E1 gets its activation if still eligible. An enemy already ahead of the entire group keeps its priority. Review the [speed tradeoff](GAMEPLAY_CALLBACKS.md#hidden-enemies-and-speed-priority) after playtesting.

### Opponent visibility of movement (confirmed)

Keep reversible movement private. Show each opponent only the parts of the move they could see when it occurred, once the move becomes permanent. This may happen during the group through a later action, or at **End** or timeout. An undone move leaves no trace in the opponent’s view or event log.

For example, if a tank moves and then attacks, show its visible movement before the attack. Apply the same event-time filter to any [earlier moves that become permanent](#undo-dependencies-confirmed). An unrelated friendly unit’s move can remain private and reversible.

### Shared-screen multiplayer (confirmed)

When control passes between local human players, hide the board and all player-specific UI before naming the next player. Wait for that player to select **Ready** before displaying their private view or starting their turn timer. This handoff intentionally reveals who acts next, even when the activating unit was hidden from the previous player. Keep the online Waiting indicator anonymous.

After **Ready**, replay committed events since the returning player last had control. Include only what that player could see at the time of each event. Omit hidden intervals and undone actions. Let the player skip directly to the current board. If there are no visible events, bypass replay automatically. Start the turn timer only when the replay finishes, is skipped or is bypassed.

### Multiplayer checks

- Test two positions with one apparent exit and no other actions. Leave the exit empty in one and place an undetected blocker there in the other. Both must offer the same activation and preview. Committing the move costs 1 AP in either case. Only then can the outcome differ.

## Round 4 — Grid, terrain, elevation, vision and combat

### Grid and movement directions (confirmed)

Use square tiles with four-way movement. Each step enters the tile immediately north, south, east or west. A diagonally adjacent destination requires at least two steps. If both intervening tiles are impassable, a unit must find a longer legal route.

### Attack range (confirmed)

On flat, open ground, use Manhattan distance for weapon range. Add the absolute horizontal and vertical tile offsets. Range 3 reaches a target two tiles east and one north (3), but excludes one two east and two north (4). This produces a diamond centered on the attacker. Standard overwatch uses the same range.

### Vision range (confirmed)

On flat, open ground, vision uses the same diamond as weapon range. Set sight and attack range independently for each unit. A unit with sight 4 and attack range 3 can spot a target two tiles east and two north but cannot hit it from that position.

### Sight across corners (confirmed)

When a sight line crosses an exact tile corner, block sight there only if both tiles flanking the crossing are opaque. For a target one tile northeast, check the tiles immediately north and east. Either one alone can be opaque without blocking that corner. Test both directions and all four diagonal orientations.

### Direct fire across corners (confirmed)

At an exact corner crossing, check the two flanking tiles for obstacles that block direct fire. Two clear sides allow a normal shot. One blocked side allows the shot with [partial corner cover](#multiple-partial-corners-confirmed). Two blocked sides prevent the shot.

### Combat damage (confirmed)

Combat has no hit-chance roll. For a legal attack, determine damage from the attacking unit’s damage values by type, the defending unit’s corresponding armor values and applicable cover. This also applies to overwatch. Identical attacks under identical conditions deal the same damage. Keep full precision through all damage modifiers. Round once at the end to the nearest whole number, with exact halves rounded up.

### Separate reviews

- **Land tiles.** The terrain review below covers movement costs, visibility, obstruction and the damage reduction from cover, including partial corner cover.
- **Unit roster.** Review damage and armor values by type for each unit. Define how those values interact. Review AP, speed, cooldown, ranges, overwatch eligibility, spotting exceptions and any benefits from committing extra AP.

### Land-tile review — original candidates

The original candidates were plains, roads, forests, swamps, deserts, mountains, hills and urban areas. See the [nine initial playtest types](#land-terrain-scope-initial-playtest) including beach.

### One land type per tile (confirmed)

Each land tile has exactly one terrain type. Painting a new type in the map editor replaces the previous one. Painting a road over forest makes that tile a road. It uses only road movement, sight, direct-fire and cover rules. No forest properties remain on that tile.

Test that a road painted over forest behaves identically to one painted over plains under otherwise identical conditions, including after saving and reloading the map.

### Ground movement classes (confirmed)

Use three ground movement classes across all terrain types. Set a cost per tile for foot, wheeled and tracked movement during the terrain review. Assign individual units to classes in the roster review.

Initial playtest costs are movement points per tile at equal elevation. The 6-point example illustrates distance on a single terrain type. Individual allowances remain open for roster review.

| Terrain | Foot | Wheeled | Tracked | Tiles with 6 points (foot / wheeled / tracked) |
| --- | ---: | ---: | ---: | --- |
| Plains | 1 | 1.5 | 1 | 6 / 4 / 6 |
| Road | 1 | 0.5 | 0.75 | 6 / 12 / 8 |
| Forest | 1.5 | 3 | 2 | 4 / 2 / 3 |
| Swamp | 2 | 4 | 3 | 3 / 1 / 2 |
| Desert | 1.5 | 2 | 1 | 4 / 3 / 6 |
| Beach | 1.5 | 2 | 1 | 4 / 3 / 6 |
| Hill | 1.5 | 2 | 1.5 | 4 / 3 / 4 |
| Mountain | 3 | Impassable | Impassable | 2 / — / — |
| Urban | 1 | 1 | 1 | 6 / 6 / 6 |

### Plains (confirmed properties)

Flat, unobstructed plains allow clear sight and direct fire and provide 0% cover.

### Roads (confirmed properties)

Flat, unobstructed roads allow clear sight and direct fire and provide 0% cover. This includes roads cut through forests.

A wheeled unit with 6 movement points can cross two plains tiles and six road tiles in one move. A tracked unit can cross three plains tiles and four road tiles. Both routes cost exactly 6 movement points.

### Forest sight (confirmed)

On flat ground, a ground observer can see through one forest tile. The second forest tile along the sight line is visible but blocks sight beyond it. Normal sight range still applies. For example, with sufficient range, an observer facing two consecutive forest tiles followed by plains can see both forest tiles but cannot see the plains beyond them. Detecting occupants is a separate check.

### Forest concealment (confirmed)

Normal ground detection reveals an enemy ground unit in a forest only from an orthogonally adjacent tile. A diagonally adjacent observer is two tiles away under the diamond distance rule. Seeing the forest from farther away reveals neither its occupants nor whether a last-seen unit has left. The existing temporary reveal rules for contact and overwatch still apply.

### Fire through forests (confirmed)

Intervening forests never block an otherwise legal shot. Each intervening forest tile halves the remaining direct-fire damage in sequence. Intervening forests have no effect on indirect fire. The separate limit on the shooter's own sight still applies.

Only count an intervening forest if the shot crosses its interior. Touching a forest corner causes no damage reduction. Forests do not count as solid obstacles for the direct-fire corner rule.

For ordinary direct fire, another unit controlled by the same player can spot a target beyond the shooter’s forest sight limit. The target must be currently detected, in weapon range and otherwise legal. A last-seen marker alone is insufficient. Standard overwatch still requires the defender’s own detection.

A target occupying a forest receives a single 25% damage reduction against both direct and indirect fire. Apply this to the remaining damage. Exclude the target’s tile from the intervening tile count.

| Shot starting at 40 damage | Direct | Indirect |
| --- | ---: | ---: |
| One intervening forest, target on plains | 20 | 40 |
| Two intervening forests, target on plains | 10 | 40 |
| No intervening forest, target in forest | 30 | 30 |
| One intervening forest, target in forest | 15 | 30 |

For two intervening forests and a target in forest, direct damage goes from 40 → 20 → 10 → 7.5, rounded to 8. A base of 33 gives 33 → 16.5 → 8.25 → 6.1875, rounded to 6.

### Swamp movement (confirmed)

Foot, wheeled and tracked units can all cross swamp tiles. Each class pays more per tile than it does in forest.

A wheeled unit with 6 points has 2 left after one swamp tile. It can continue onto a plains tile but cannot enter a second swamp tile.

### Swamp vision (confirmed)

Flat swamps are open marshes. Ground observers can see through them and detect occupants at normal sight range. Swamp terrain adds no concealment.

### Swamp cover (confirmed)

A target in a swamp takes 10% less direct-fire damage and full indirect-fire damage. A 40-damage attack deals 36 direct or 40 indirect damage. Intervening swamp tiles allow both types of fire through without reducing damage.

### Desert sight and cover (confirmed)

Use soft sand for desert terrain.

Flat desert has clear sight, no concealment and 0% cover. Intervening desert tiles allow direct and indirect fire without reducing damage.

### Hills, mountains and elevation (confirmed)

Hill and mountain are distinct land types representing rough and rocky ground. Elevation is a separate property of every tile. Painting terrain preserves elevation, and changing elevation preserves terrain. For example, painting a road over a mountain replaces its rocky terrain with road at the same height. A forest can also occupy high ground.

### Hill sight and cover (confirmed)

At equal elevation, hill terrain allows clear sight and shots through it without penalty. Hill occupants take 25% less direct damage and full indirect damage. A 40-damage attack deals 30 direct or 40 indirect damage.

### Mountain movement (confirmed)

Of the ground movement classes, only foot units may enter mountain terrain. For initial playtesting, entering a mountain tile at equal elevation costs 3 movement points. A foot unit with 6 points can cross two mountain tiles. Wheeled and tracked units cannot enter even at equal elevation. A road painted through mountains replaces the mountain terrain on its tiles, so road movement rules apply there. Apply [elevation limits](#elevation-limits-per-step-confirmed) separately.

### Mountain sight and direct fire (confirmed)

At equal elevation, ground units can see and fire into a mountain tile. An intervening mountain tile blocks both ground sight and direct fire through its interior. Spotting by another unit cannot allow a direct shot through the rock. Apply the solid obstacle rules at exact corner crossings.

### Mountain occupant cover (confirmed)

A foot unit occupying a mountain tile takes 50% less direct damage and 25% less indirect damage. An attack worth 40 damage before cover deals 20 direct or 30 indirect damage.

### Mountain corner cover (confirmed)

At an exact corner with a mountain on one side and an open tile on the other, reduce direct damage by 10%. A 40-damage shot deals 36 before other modifiers. Two solid sides still block the shot.

### Urban terrain (confirmed)

An urban tile represents a city block with accessible streets. Foot, wheeled and tracked units may enter. Individual buildings remain separate game objects. The streets within a city block do not add a second road terrain type.

For initial playtesting, entering an urban tile costs 1 movement point for every ground class at equal elevation. With 6 points, any ground unit can cross 6 urban tiles.

At equal elevation, urban streets allow clear ground sight and direct fire through the tile. Only occupants receive urban cover. Protection varies by occupant type. Foot units can take more effective shelter in buildings than vehicles.

### Urban cover (initial playtest)

| Occupant | Direct reduction | Indirect reduction | Damage from a 40-point attack of either type |
| --- | ---: | ---: | ---: |
| Foot | 50% | 50% | 20 |
| Wheeled | 25% | 25% | 30 |
| Tracked | 25% | 25% | 30 |
| Parked aircraft, if permitted | 25% | 25% | 30 |

### Elevation levels (confirmed)

The map editor supports seven integer elevation levels from −3 through +3. Level 0 is the baseline. Terrain type remains independent of elevation.

### Elevation limits per step (confirmed)

Foot units can climb or descend up to 2 levels per step. Wheeled and tracked units can climb or descend up to 1. Apply these limits between each pair of neighboring tiles alongside terrain restrictions. For example, a road from −1 directly to +1 is traversable on foot. Vehicles need an intermediate step at 0.

### Uphill movement (confirmed)

Add 1 movement point per level climbed to the destination tile’s terrain cost. A foot unit climbing two levels onto plains pays 1 + 2 = 3 points. A wheeled unit climbing one level onto a road pays 0.5 + 1 = 1.5 points.

### Downhill movement (confirmed)

Descending costs only the destination terrain cost. A foot unit descending two levels onto plains pays 1 point. Height limits still apply. Calculate each step separately, so descending after a climb never refunds the uphill cost.

### Downhill sight range (confirmed)

For each lower target tile, add 1 tile of ground sight range per level the observer stands above it, without a separate cap. On an unobstructed sight line, an observer with sight 4 at elevation +3 can see 5 tiles away at +2, 7 at 0 and 10 at −3. Use diamond distance and apply visibility and concealment checks separately.

### Uphill sight range (confirmed)

Subtract 1 tile of ground sight range per level the target is above the observer, down to a minimum range of 1. A unit with sight 4 looking up 3 or more levels has range 1. The combined range rule for each target tile is

    Sight range = max(1, base sight + observer elevation − target elevation)

The minimum applies to range only. Obstructions and concealment still apply.

### Intervening ridges (confirmed)

Terrain rising above the straight sight line between observer and target blocks ground sight, even if the observer stands higher than the ridge. From +3 to −1 the line is at +1 halfway across. A ridge at +2 there hides the target. Test the reverse direction as well, with both observers in range.

### Fire across ridges (confirmed)

A ridge above the straight sight line blocks direct fire even if another friendly unit spots the target. Indirect fire can cross the ridge without a trajectory clearance check when the target is spotted, in range and otherwise legal.

### Weapon range and elevation (confirmed)

Elevation does not change direct or indirect weapon range. A range-4 weapon reaches up to 4 tiles by diamond distance uphill, downhill or on level ground. Detection and line of fire remain separate checks.

### Damage and elevation (confirmed)

Elevation alone does not modify damage. Apply the same damage, armor and cover calculation to legal attacks uphill, downhill and on level ground.

### Ridge protection from splash damage (confirmed)

Check the line from the impact tile to each affected tile individually. Halve remaining splash damage once per distinct ridge above that line, before applying the target’s cover. A continuous stretch above the line counts once. Two stretches separated by terrain at or below the line count twice, reducing 40 damage to 20 and then 10. For example, 40 indirect splash damage reaches a forest occupant behind one ridge as 40 × 0.5 × 0.75 = 15 damage. A ridge crossed by the incoming shell has no effect unless it also lies between impact and target.

### Blast radius (confirmed)

Standard blasts use diamond distance from the impact tile. Include the impact tile and all tiles within the radius. A radius of 2 covers 13 tiles away from map edges, with 1 at the center, 4 at distance 1 and 8 at distance 2.

### Blast damage by distance (confirmed)

Apply full base damage throughout the blast radius. A 40-damage blast starts at 40 on the impact tile and every affected ring. Resolve armor, intervening ridges and cover for each target.

### Friendly fire from blasts (confirmed)

Warn the player in the targeting preview when a blast would hit friendly units or buildings. Apply the same full base damage, armor, ridge and cover rules regardless of ownership. Only show information available to the acting player.

### Indirect area targeting (confirmed)

An indirect area attack may target any currently visible tile in range, including empty ground. The impact tile must be visible even if a last-seen marker is present. On a [bridge](#bridges-initial-playtest), require visibility of the chosen impact surface. A visible forest tile can be targeted without detecting its occupant. Hidden occupants must never change the preview or target eligibility.

### Concealed blast targets (confirmed)

Resolve damage to concealed enemies privately. The attacker sees the same explosion as on empty ground. Suppress hit indicators, damage numbers, kill notices and event log entries for undetected targets. Preserve last-seen markers until normal observation clears them. [Attack undo](#attack-commitment-confirmed) is unavailable in every case.

### Concealed attackers (confirmed)

Ordinary direct fire reveals the shooter to the defending player during the attack animation. Restore normal visibility afterward and apply the usual last-seen rules. Ordinary indirect fire leaves an undetected shooter concealed. Show the incoming attack and visible effects without exposing the indirect shooter’s firing position, identity or timeline entry. Overwatch retains its own reveal rule.

### Single-target direct fire (confirmed)

Require a currently spotted enemy unit or building for single-target direct fire. A visible tile or a last-seen marker alone is insufficient. Only area weapons may target visible empty ground.

### Intervening ground units (confirmed)

Ground units between the shooter and a legal target do not block direct fire, regardless of ownership. Continue to apply targeting, range and terrain checks. Blast damage can still affect any unit inside the impact area.

### Building visibility and direct fire (confirmed)

Individual building objects do not block ground sight or direct fire through their tiles. Use the terrain and elevation beneath the building for those checks, including on urban tiles.

### Passing through friendly ground units (confirmed)

Ground units may pass through their own friendly ground units at normal movement cost. Only one ground unit may end movement on a tile.

### Forced stops after passage (confirmed)

Across all movement types, if hidden occupancy prevents a legal stop after permitted passage through occupied tiles, use the last legal stopping position along the route, including the origin if necessary. Preserve normal contact, sighting and reaction results from the outward move. Keep the 1 AP spent and the move locked. Charge only outward steps actually entered, including occupied transit tiles. Never charge for the blocked entry.

The fallback itself is a position correction. It costs no AP or movement, retriggers no sightings or overwatch and grants no return-path vision. Resume normal observation from the final position. This does not change which occupants allow passage.

For example, a tank starts on A, enters a friendly-occupied plains tile B and discovers a blocker on C. It finishes on A having spent 1 AP and 1 movement point on level ground. It never entered C.

### Friendly building occupancy (confirmed)

A ground unit may enter and end movement on a tile containing one of its own buildings. The building and unit coexist. The one-ground-unit limit still applies.

### Targeting a shared tile (confirmed)

When a unit and a building on the same tile are both visible and legal targets, the attacker chooses either one for single-target direct fire. Only the selected target takes damage. Apply visibility and weapon eligibility to each target independently.

### Enemy building occupancy (confirmed)

Any ground unit that can legally reach an unguarded enemy building tile may enter and occupy it, even if that unit cannot capture the building. Determine capture eligibility separately. A defending ground unit still blocks entry.

### Building suspension during enemy occupation (confirmed)

An enemy ground unit occupying a building suspends its operations, even if the unit cannot capture it. Occupation alone leaves ownership unchanged. Lift the suspension when the occupying unit leaves or is destroyed. [Supply capacity from ownership](#building-supply-confirmed) is an explicit exception and persists while the building remains owned and intact.

Only an actual ground unit can impose this suspension. A beached lander or parked aircraft occupies the ground slot and can be targeted there, but neither suspends operations or captures the building. This grants no new placement, landing or repair rights. A physically blocked exit follows [deployment rules](#automatic-deployment-confirmed). Round 7 defines legal spawn locations.

Freeze the building’s activation countdown during occupation. Preserve the exact ticks remaining without automatic skips, recovery discounts or accumulated activations. Resume that countdown when occupation ends with ownership unchanged. A factory due at tick 13 occupied from tick 10 until tick 18 resumes with 3 ticks left and activates at tick 21. [Production progress freezes separately](#production-during-occupation-confirmed).

If the building was already due when occupied, preserve zero ticks. If still released, under the same ownership and eligible after the current group or scheduled batch and its result checks, insert it once among the remaining actors on the release tick. Use normal speed and seeded priority for that tick. Never interrupt a group, reopen a completed activation or add a one-tick delay. A released factory can count toward production recovery during the result check before it acts.

### Start of occupation (confirmed)

Check the group’s final positions at **End**, including after [an action finishes at timeout](#end-undo-and-the-turn-timer-confirmed). Only a ground unit still on the enemy building then begins occupation. Passing through or stopping and leaving within the group does not suspend operations. A temporary stop alone does not lock undo. Other locks still apply.

### Undoing departure (confirmed)

Leaving an occupied building resumes its countdown and does not by itself lock undo. Apply normal undo restrictions. Undoing departure restores occupation and suspension with exactly the same ticks remaining. No simulation ticks pass during the group.

### Steps exceeding the full movement allowance (confirmed)

With its full movement allowance available, a ground unit may spend it all to enter one otherwise legal tile costing more than that allowance. The move costs the normal 1 AP. Terrain prohibitions and elevation limits still apply. A partially spent allowance cannot use this exception.

A wheeled unit with 4 points can climb one level into swamp (4 + 1) and has no movement left. With 3 of 4 points remaining it cannot take that step.

### Movement review (confirmed)

Revisit all movement rules after playtesting under the [standing movement review](GAMEPLAY_CALLBACKS.md#standing-movement-review). Include future movement decisions as well.

### Minimum movement by class (confirmed)

Set a separate minimum movement allowance for each mobile ground class. Assign individual allowances during roster review.

### Foot movement minimum (initial playtest)

Mobile foot units have at least 2 movement points per activation. [Revisit this minimum after playtesting](GAMEPLAY_CALLBACKS.md#foot-movement-minimum).

### Wheeled movement minimum (initial playtest)

Mobile wheeled units have at least 3 movement points per activation. On level ground this covers two plains tiles or six road tiles.

### Tracked movement minimum (initial playtest)

Mobile tracked units have at least 3 movement points per activation. On level ground this covers three plains tiles or four road tiles.

### Avoid overwatch toggle (confirmed)

During route preview, let the player switch **Avoid overwatch** on or off and recalculate the route to the same destination without spending AP. Off minimizes movement cost. On prefers an affordable route avoiding all visible enemy overwatch coverage, then minimizes movement cost among those routes. Use only coverage information available to the moving player. Hidden threats never change the suggested path. Starting the move commits the route under the existing movement rules.

**Avoid overwatch** starts on by default.

Remember the toggle separately for each player throughout the match, across moves, units and activations. A new match starts with it on for everyone.

### Unavoidable overwatch (confirmed)

With avoidance on, if every affordable route crosses visible overwatch coverage, warn in the preview. Minimize the number of distinct visible defenders covering entered tiles, then minimize movement cost. Count a defender once even if several steps cross its coverage.

### Route ties (confirmed)

After applying the selected routing preference, break ties by fewest steps, then fewest changes of direction, then a fixed direction order.

At the first differing step, prefer map north, then east, south and west. Camera rotation never changes this order.

### Manual route editing (confirmed)

During preview, players can add, move or remove waypoints or draw an exact tile-by-tile path. Both methods edit one move and cost no AP until movement starts.

### Manual routes and overwatch (confirmed)

Preserve drawn steps and ordered waypoints when toggling avoidance. Apply routing preferences only to unconstrained portions, evaluating exposure and cost across the entire route. With avoidance on, warn about visible exposure but allow a legal manual route without disabling avoidance.

### Shortening a manual route (confirmed)

When a manual route exceeds the available movement budget, offer to shorten it to the last affordable legal stopping tile along that path. Apply the costly-step exception first. Use only visible information and skip friendly-occupied tiles as stopping points. Never shorten automatically.

For example, with 4 points on a five-step plains route costing 1 per step, offer step 4. If a friendly ground unit occupies step 4, offer step 3 if clear.

### Land terrain scope (initial playtest)

The original eight land types are plains, road, forest, swamp, desert, hill, mountain and urban. The coastline review added [beach](#beaches-confirmed) as a ninth type. [Revisit additional land types after playtesting](GAMEPLAY_CALLBACKS.md#additional-land-types). Snow, ice, rubble and ruins remain candidates only.

### Water terrain (initial playtest)

Use one water type without shallow or deep categories. [Revisit depth after playtesting](GAMEPLAY_CALLBACKS.md#water-depth-and-naval-routes). See the separate coastline, river and vessel rules below.

### Beaches (confirmed)

Beach is a distinct land type that follows desert rules. Landers can land on beaches. At equal elevation, entering costs 1.5 points on foot, 2 wheeled and 1 tracked. Flat beaches have clear sight, no concealment and 0% cover. Intervening beaches do not reduce direct or indirect damage.

Only beach terrain permits landers to land. Coastal desert and all other land types are ineligible. See [boarding and unloading](#beach-landings-confirmed).

### Bridges (initial playtest)

Include bridges for ground crossings over water.

Vessels may pass beneath every bridge. A bridge alone never closes a water route.

Ground units on the deck and vessels beneath it may end movement on the same tile regardless of ownership. Apply occupancy limits separately for each surface.

Use road movement costs on the deck. At equal elevation, each step costs 1 point on foot, 0.5 wheeled or 0.75 tracked.

A level bridge deck allows clear sight and direct fire along the span. Deck occupants receive 0% cover from the bridge.

The deck blocks sight through its surface in both directions. A tank cannot see a vessel directly underneath through the deck, and the vessel cannot see the tank through it.

Treat the deck and the water beneath it as separate surfaces for visibility and area targeting, even when their numeric elevations coincide. Choose a currently visible impact surface and trace blast effects from it. Seeing the deck alone never permits aiming at the water. An independent view along the channel can reveal the water without revealing every occupant. Apply deck obstruction when a sight line crosses the deck, including from directly above. Sonar along the water remains available.

The deck also blocks direct fire through its surface in both directions, even if another unit spots the target.

Halve blast damage passing through the deck in either direction. For a 40-point blast on the deck, an eligible vessel directly below takes 20 before other modifiers. This does not change which domains a weapon can damage.

Use a flat deck at the higher bank’s elevation. Apply normal step limits and uphill costs at both ends. From a bank at 0 onto a deck at +1, a wheeled unit pays 0.5 + 1 = 1.5 points.

Bridges are permanent for initial playtesting. [Revisit destructible bridges after playtesting](GAMEPLAY_CALLBACKS.md#destructible-bridges).

### Rivers (confirmed)

Represent rivers with ordinary water tiles. Use the same navigation and bridge rules as other water. Rivers add no separate current or crossing effects.

### Sight over forests (confirmed)

Ignore an intervening forest for ground sight when the sight line clears its ground by at least 1 elevation level. Otherwise count it toward the normal forest sight limit. An observer and target both at +1 can see across two forests at 0. Target concealment still applies.

### Direct fire over forests (confirmed)

At 1 or more levels of clearance above forest ground, an intervening forest does not halve direct damage. Below that threshold apply normal forest attenuation. Target cover remains separate.

### Height along sight and fire lines (confirmed)

For ground sight and direct fire, sample the line halfway between where it enters and exits each intervening tile’s interior. A line descending from 1.5 to 0.5 levels above forest ground samples at 1 and clears the trees in either direction. Exact corner crossings remain separate.

### Sight and fire over mountains (confirmed)

Ground sight and direct fire clear intervening mountain terrain at least 2 levels above the mountain tile’s ground. Below that clearance the rock blocks both.

### Height at exact corners (confirmed)

Evaluate each flanking tile against the sight or direct-fire line at the exact crossing height. Ignore cleared obstacles. Apply the existing corner rules to the remaining solid sides. At +2, a mountain at 0 clears while one at +1 still obstructs. Touching a forest corner still adds no tree penalty.

### Raised ground at corners (confirmed)

When one flanking tile rises above the line and the other side is clear, reduce direct damage by 10%, matching mountain corner cover. A 40-point shot becomes 36 before further modifiers.

### Multiple partial corners (confirmed)

Apply a 10% reduction to remaining direct damage at each partially blocked corner. A 40-point shot through two such corners becomes 36 then 32.4, rounded once to 32. Two blocked sides at any crossing still prevent the shot.

### Airborne elevation (confirmed)

All airborne units share one fixed map elevation above all terrain. Crossing valleys or ridges does not change flight elevation.

Use +5 for airborne units. A level line at +5 clears the highest mountain ground at +3 by exactly 2 levels.

### Sight range involving aircraft (confirmed)

When either observer or target is airborne, use the observer’s base sight range in horizontal diamond distance without uphill or downhill adjustment.

### Airborne sight lines (confirmed)

Apply normal intervening terrain and corner checks when either endpoint is airborne. Use +5 for airborne endpoints and sample sloping lines at the usual tile segment midpoints.

### Aerial detection in forests (confirmed)

Normal airborne observers can detect forest ground occupants only directly overhead or at horizontal diamond distance 1. Sight range and obstruction checks still apply.

### Airborne direct fire (confirmed)

Use normal terrain obstruction, intervening forest damage and corner rules for direct fire involving aircraft. Trace the shot with airborne endpoints at +5. Spotting cannot bypass solid obstacles.

### Airborne target cover (confirmed)

Airborne targets receive no cover from the ground tile beneath them. Intervening obstacles still affect the shot.

### Damage modifier order (confirmed)

Resolve armor before terrain reductions. Apply intervening reductions before occupant cover, retaining full precision until final rounding. Armor formulas and individual values remain open for roster review.

### Minimum damage (confirmed)

After armor and all terrain modifiers, a positive result deals at least 1 damage. Apply the existing rounding rule once, with this minimum. Zero or lower deals 0. For example, 0.4 deals 1 and 0 stays 0.

### Damage immunity and attack options (confirmed)

Support explicit immunity to damage types. Immune damage contributes zero and cannot trigger the minimum. When a visible defender is immune to an entire attack, exclude it from suggested targets and prevent that attack against it. On inspection show a brief message such as “Target is immune to X damage” using the actual damage type. Never reveal concealed occupants through eligibility or messages. Preserve area targeting of visible tiles independently of their occupants.

### Weapon targeting restrictions (confirmed)

Check weapon eligibility separately from damage immunity. A tank cannon cannot target an airborne fighter because it cannot target airborne units. Omit the attack option and explain “Cannot target airborne units” on inspection. An eligible anti-air weapon may use the same damage type. Only actual immunity warrants the immunity message.

### Splash through forests (confirmed)

Intervening trees do not reduce splash damage. Apply normal ridge protection and the target’s own terrain cover.

### Splash through mountains (confirmed)

Trace from impact to target. Intervening mountain rock with less than 2 levels of clearance joins raised ground in the same continuous barrier. Halve remaining splash once per distinct barrier, even when both terrain and elevation obstruct the same stretch.

### Splash at corners (confirmed)

At an exact corner, count a barrier only if both flanking sides obstruct the impact-to-target line at the crossing height. Include it in the continuous barrier count. One obstructed side gives no splash reduction.

### Blast domains (confirmed)

Define which domains each weapon’s blast affects separately from what it can target. Apply the blast only to eligible targets regardless of ownership. Confirm individual assignments in roster review.

### Blast patterns (initial playtest)

Use diamond blasts only. [Revisit special patterns after playtesting](GAMEPLAY_CALLBACKS.md#special-blast-patterns).

### Unit health (initial playtest)

All units have 100 maximum HP. A 25-damage hit removes one quarter of full health. Building health remains separate.

### Damaged units (confirmed)

Units retain full effectiveness from 100 HP down to 1 HP. Lost health alone imposes no penalties.

### Unit destruction (confirmed)

Immediately destroy a unit at 0 HP. Stop its actions, remove it from the activation schedule and end any occupation it maintained. Respect existing fog and last-seen rules.

### Wreckage (confirmed)

Show a brief destruction effect where visible. Leave no persistent wreck, movement obstruction or cover. The destroyed unit’s space becomes available immediately.

### Unit repairs (initial playtest)

Include repairs that restore lost HP to surviving units up to their 100 HP maximum.

### Repair providers (confirmed)

Designated friendly buildings and dedicated support units can repair damaged units. Review specific providers in the building and roster rounds.

### Repair timing (confirmed)

The provider initiates repairs during its own activation and spends its own AP. The recipient spends no AP. Building AP budgets remain open.

### Repair AP cost (confirmed)

Each repair requires at least 1 AP and consumes all of the provider’s remaining AP. No AP remains for a recovery discount or another action.

### Repair range (confirmed)

Standard repairs reach eligible recipients on the provider’s tile or one orthogonally adjacent tile. Diagonal neighbors are out of range.

### Repair scaling (confirmed)

The first AP provides the base repair. Each additional AP spent adds a smaller bonus than the first AP.

### Repair amounts (initial playtest)

Restore 20 HP for the first AP plus 10 HP for each additional AP, capped at the recipient’s maximum health. A 2 AP repair raises 40 HP to 70 or 90 HP to 100.

### Repair resource cost (confirmed)

Repairs cost the provider AP only. Restoring HP consumes no economic resources.

### Mobile self-repair (confirmed)

A mobile support unit cannot repair itself. It needs a different eligible provider.

### Repeated repairs (initial playtest)

A unit can receive multiple repairs between its activations up to full health. Two 2 AP repairs take a unit from 20 to 80 HP.

### Repair eligibility (confirmed)

Define eligible recipient types separately for each provider during building and roster reviews. No specific provider or recipient list is assigned yet.

### Repair height limit (confirmed)

Standard repairs require an elevation difference of at most 1 level in addition to horizontal range and provider eligibility.

### Airborne movement cost (confirmed)

Each orthogonal step while airborne costs 1 movement point regardless of terrain or elevation below.

### Aircraft landing sites (confirmed)

Aircraft may land at designated facilities only. Assign eligible facilities in the building and roster reviews.

### Landing during movement (confirmed)

Declare landing as part of a move to an eligible facility, even when starting the move spends the aircraft’s last AP. Alternatively, an aircraft already directly overhead can order landing with at least 1 AP and no horizontal step. A move that ended airborne at 0 AP cannot add a landing afterward.

Successful landing consumes all remaining AP and immediately ends the aircraft’s activation. No AP remains for cooldown recovery. This replaces the earlier fixed 1 AP landing rule. See [blocked transitions](#blocked-transitions-confirmed) for failed attempts.

### Aircraft takeoff (confirmed)

Include takeoff in the first move from a facility for 1 AP total. A 2 AP aircraft can take off, move and retain 1 AP for a legal attack.

### Aircraft fuel (deferred)

Aircraft operate without fuel limits in initial playtesting. [Revisit fuel after playtesting](GAMEPLAY_CALLBACKS.md#aircraft-fuel-and-patrols).

### Airborne occupancy (confirmed)

Only one airborne unit may end movement above a tile. Airspace occupancy is independent of units on the ground or water below.

### Airborne passage (confirmed)

Aircraft can fly through friendly or enemy aircraft without stopping. An occupied air tile cannot be an airborne endpoint. During takeoff and a declared landing, passage through the air above a facility still uses this transit rule. Successful landing ends in the ground slot. Apply the [forced stop rule](#forced-stops-after-passage-confirmed) if a hidden occupant prevents stopping. If no airborne stopping position was available after launch, the last legal position is the original ground slot.

### Landed aircraft occupancy (confirmed)

A landed aircraft occupies the facility tile’s single ground unit slot and frees the airspace above it. Any occupant already in that slot prevents landing. A parked aircraft [does not suspend building operations](#building-suspension-during-enemy-occupation-confirmed).

### Parked aircraft targeting (confirmed)

A landed aircraft counts as a ground target until takeoff. Ground-target weapons can engage it subject to normal rules. Air-only weapons cannot. A tank cannon can target a parked fighter. The [urban cover playtest value](#urban-cover-initial-playtest) grants no ground movement class or landing permission.

### Air interception (confirmed)

Use standard overwatch for interception by eligible units. The defender stays in place and resolves its normal reaction. Assign eligibility during roster review.

### Overwatch on takeoff (confirmed)

Check overwatch immediately as the aircraft becomes airborne above its facility, before its first horizontal step. Use airborne target eligibility.

### Overwatch on touchdown (confirmed)

Check ground overwatch as the aircraft lands and becomes a ground target. Airborne approach checks still apply. A defender that already fired has spent its reaction.

### Surface vessel access (initial playtest)

All surface vessels may navigate any ordinary water tile, including one-tile rivers and water under bridges.

### Surface vessel movement cost (confirmed)

Each orthogonal step on water costs a surface vessel 1 movement point, including rivers and water under bridges.

### Surface vessel occupancy (confirmed)

One surface vessel may end movement per water tile. Vessels may pass through friendly surface vessels at normal cost. Enemy surface vessels block passage.

### Submarine states (confirmed)

Submarines may dive and surface. While surfaced, submarines use normal surface vessel rules.

### Submerged occupancy (confirmed)

Each water tile has one submerged slot independent of its surface vessel slot. A submarine may travel or stop beneath a friendly or enemy ship. Surfacing requires a vacant surface slot.

### Diving and surfacing (confirmed)

Diving or surfacing is a separate 1 AP action. Neither triggers overwatch on its own. A submarine can use any remaining AP for legal actions. A subsequent movement step uses normal detection and targeting in the new state.

### Blocked transitions (confirmed)

Diving requires a vacant submerged slot, surfacing a vacant surface slot and landing a vacant ground slot. Known occupied destinations prevent the transition. A hidden occupant changes neither preview nor apparent eligibility. If it blocks the attempt, charge 1 AP total including any approach within that move. Retain actual outward movement costs, apply normal contact reveal and pause, and lock undo. Keep the last legal position and state under the [forced stop rule](#forced-stops-after-passage-confirmed).

For example, a blocked surfacing leaves the submarine submerged. A fighter that approaches with 3 AP and finds a hidden ground blocker has 2 AP left and stays airborne if the air slot is free. Resolve actual approach reactions normally. A transition that never occurred triggers no reaction.

### Submerged movement (initial playtest)

Each submerged step costs 1.5 movement points. A submarine with 6 points can travel four tiles submerged or six surfaced. Both states share the same activation movement budget.

### Submerged detection (confirmed)

Normal observation detects a submerged submarine with sonar or from directly overhead on the same tile with no deck intervening. A vessel beneath a bridge can still be directly above the submarine. Adjacency alone is insufficient.

### Active sonar (confirmed)

Sonar requires a deliberate scan costing AP. There is no passive sonar detection. Directly overhead detection remains available without a scan.

### Sonar cost (confirmed)

Each active sonar scan costs 2 AP. A provider with only 2 AP cannot also attack that activation.

### Sonar duration (confirmed)

A scan reveals detected submarines until the scanning group ends by **End** or timeout. Switching units in that group preserves the reveal. At group end, return to normal detection and last-seen rules. [Review duration](GAMEPLAY_CALLBACKS.md#sonar-duration-and-group-timing) and [submarine scanning overall](GAMEPLAY_CALLBACKS.md#submarine-scanning-review) after playtesting.

### Sonar coverage (confirmed)

Measure sonar range by horizontal diamond distance. Intervening land blocks the straight scan line. Sonar cannot route around a peninsula. Water beneath bridges remains water.

### Sonar corners (confirmed)

At an exact corner crossing, land blocks sonar only when both flanking tiles are land.

### Sonar radius (initial playtest)

Default to radius 4 centered on the scanner, covering up to 41 tiles including the center. During Round 8, show a side-by-side overview of proposed sonar providers before adjusting individual ranges.

### Active sonar reveal (confirmed)

Briefly reveal the scanner to the owner of each submarine detected by the scan. Resume normal visibility and last-seen rules afterward.

### Sonar undo (confirmed)

Every executed scan permanently locks undo for that scan, even when no submarine is found. The 2 AP remain spent.

### Submerged weapons (confirmed)

Only designated weapons can fire while submerged. Assign underwater capability per weapon in Round 8.

### Submerged attack visibility (confirmed)

Apply normal attack reveal rules underwater. Direct fire briefly reveals the submarine to the defender. Ordinary indirect fire preserves concealment. Overwatch retains its own reveal rule.

### Submarine access (confirmed)

Submarines may dive and travel submerged in all water, including rivers, coastal tiles and water beneath bridges. Normal slot limits apply.

### Submerged passage (confirmed)

Submerged submarines may pass through friendly submerged submarines only. Apply normal hidden blocker rules to contact with an undetected enemy in the underwater slot, including [stopping at the last legal tile](#forced-stops-after-passage-confirmed), revealing the blocker and locking undo.

### Beach landings (confirmed)

A lander can stay in orthogonally adjacent water and unload onto a beach, or move onto the beach itself and unload beside it. Both approaches require a beach. This replaces the beach-first-only decision.

### Beached lander occupancy (confirmed)

A beached lander occupies the beach tile’s single ground slot. It can beach only if that slot is vacant. No other ground unit can end movement there while the lander remains. The craft [does not suspend building operations](#building-suspension-during-enemy-occupation-confirmed).

### Beached lander targeting (confirmed)

A beached lander counts as both a ground and a surface vessel target. Either category qualifies for targeting, subject to normal attack restrictions. This leaves its single ground slot unchanged. Blast eligibility is separate.

### Beached lander blasts (confirmed)

A blast affecting ground units, surface vessels or both affects a beached lander once. A 40-damage blast covering both domains starts at 40 damage before modifiers.

### Lander boarding positions (confirmed)

An eligible passenger can board from a beach into a lander in orthogonally adjacent water, or from an orthogonally adjacent land tile into a beached lander. Diagonal boarding is excluded.

### Boarding initiative (confirmed)

Either the passenger or the lander can initiate boarding on its own activation. Only the initiator pays AP. The other participant needs no simultaneous activation and gains no extra turn. See [passenger countdowns](#passenger-countdowns-confirmed) for timing aboard.

Successful boarding and unloading affect both participants and are irreversible. Apply [undo dependencies](#undo-dependencies-confirmed) to both, including movement needed for the transfer, actions that determine frozen recovery and any canceled passenger stance. A blocked unload locks the attempt and its prerequisites without completing the transfer. End and timeout preserve these results exactly once.

### Boarding cost (confirmed)

The initiator spends 1 AP per passenger boarded. A lander starting with 2 AP can board one passenger and spend its remaining 1 AP on a legal move within its movement allowance.

### Passenger countdowns (confirmed)

Freeze a passenger’s pending activation countdown while aboard. No passenger activations, automatic skips or additional recovery occur in transit. Resume the stored delay on unloading with a [one-tick minimum](#minimum-delay-after-unloading-confirmed). Boarding at tick 8 when due at 11 preserves 3 ticks. Unloading at tick 20 schedules activation at 23. This leaves the lander to initiate unloading. For active passengers see [boarding during an active group](#boarding-during-an-active-group-confirmed).

### Boarding during an active group (confirmed)

Boarding ends an active passenger’s activation. Freeze its normal AP-adjusted delay using its own remaining AP after boarding. Apply recovery once, including on timeout. With 2 starting AP and a normal delay of 12 ticks, fresh infantry freeze 9 ticks when paying 1 AP themselves or 6 when the lander pays. No AP carries over.

Every passenger in the [acting group](#group-activation-start-confirmed) has started, even if never selected. If a lander collects a passenger that already skipped or finished, freeze the resulting delay once. A skipped passenger with normal delay 12 freezes 6 ticks. It cannot initiate boarding during that skipped activation.

### Minimum delay after unloading (confirmed)

Resume a frozen countdown with a minimum of 1 tick. A passenger due in a later group on the boarding tick freezes at 0. Unloading at tick 20 makes it due at 21. Positive delays are unchanged.

### Unloading cost (confirmed)

The lander initiates unloading and pays 1 AP per passenger. A lander with 2 AP can move once and unload one passenger, leaving 0 AP for recovery. Lander AP budgets remain open. See [playtest capacity](#lander-capacity-initial-playtest).

### Unloading from a beached lander (confirmed)

Unload into a vacant ground slot on an orthogonally adjacent land tile. Apply the passenger’s terrain restrictions and elevation step limit from the beach. From elevation 0 onto plains at +2, foot units qualify but wheeled and tracked units do not. Offshore unloading still requires a beach.

### Offshore transfers (initial playtest)

For offshore boarding and unloading, apply the passenger’s normal elevation step limit between the water and the orthogonally adjacent beach in either direction. [Revisit after gameplay testing](GAMEPLAY_CALLBACKS.md#unloading-and-exposure). The [lander’s own limit](#lander-elevation-limit-confirmed) applies when the craft crosses.

### Boarding a beached lander (confirmed)

Apply the passenger’s normal elevation step limit between the adjacent land tile and the beached lander, regardless of who initiates boarding. This matches unloading from the beach.

### Lander elevation limit (confirmed)

A lander can cross at most one elevation level between water and beach in either direction. This limit applies to the craft itself, independently of offshore passenger transfers.

### Lander shore movement (confirmed)

Beaching and returning to water are orthogonal steps within normal movement. Neither costs extra AP. A move costs 1 AP and uses the shared activation movement allowance. With enough movement points, a 2 AP lander can sail and beach in one move, then unload one passenger for 1 AP.

### Lateral repositioning (confirmed)

A lander may move laterally between orthogonally adjacent beach tiles. From any beach tile it may enter any legal orthogonally adjacent water tile, even without shifting or when entering a disconnected body of water. This supersedes both earlier exit restrictions. Apply normal elevation, surface passage and stopping rules.

### Lander crossing cost (confirmed)

Crossing between water and beach in either direction costs 1 movement point plus 1 if uphill. From water at 0 to beach at +1 costs 2, returning costs 1. This applies to the craft’s movement only.

### Lateral lander cost (confirmed)

Each beach-to-beach step costs a lander 2 movement points plus 1 per level climbed. A level step or legal descent costs 2.

### Lateral lander elevation (confirmed)

A lander may climb or descend at most one level per beach-to-beach step. A one-level climb costs 3 movement points, a one-level descent costs 2.

### Lander shoreline access (confirmed)

Every beach tile a lander enters must have at least one orthogonally adjacent water tile within one elevation level. Ignore water occupants for this terrain check. Actual entry into water follows normal vessel occupancy and hidden blocker rules.

### Hidden blockers during unloading (confirmed)

An undetected enemy never changes the unload preview or apparent eligibility. On contact, spend 1 lander AP, keep the passenger aboard with its countdown frozen and lock undo for the attempt. Apply the usual five-second contact reveal and timer pause, then normal visibility and last-seen rules.

### Overwatch on unloading (confirmed)

Check normal overwatch against the passenger when it successfully enters the destination tile. A blocked unload produces no passenger entry. A defender that already fired at the lander has spent its shot. Remove destroyed passengers from the schedule immediately.

### Overwatch on boarding (confirmed)

Boarding itself triggers no extra overwatch check against the passenger, regardless of who pays. Movement to the boarding position and movement by the lander still trigger normal checks.

### Cargo inspection (confirmed)

Opponents inspecting a visible lander receive no cargo information, including whether it is empty. Do not expose passengers or their frozen delays through the lander’s presentation or forecast. Players may draw inferences from observed transfers and [the craft's own visible initiative](#inference-from-visible-initiative-confirmed).

### Transfer visibility (confirmed)

Show each opponent only changes visible to them at the time of boarding or unloading, including in replay. A visible craft gives no transfer cue for a hidden passenger. A visible passenger appearing or disappearing does not identify a hidden craft. Apply normal last-seen rules.

### Passenger vision (confirmed)

While aboard, passengers provide no vision. Use the lander’s own vision alongside other independent observers. Apply normal loss of sight, forecast and last-seen rules immediately when boarding removes the last observer.

### Passenger protection (confirmed)

Passengers aboard a surviving lander cannot be targeted by direct fire and take no damage from direct fire or blasts. Resolve attacks against the lander normally. See [lander destruction](#lander-destruction-confirmed) for passenger losses.

### Passenger overwatch cancellation (confirmed)

Boarding cancels pending or armed passenger overwatch without refunding committed AP. Unloading does not restore it. This ends the stance early even when the passenger’s next activation is still pending. A pending stance can still be undone before boarding under normal rules.

### Lander passenger slots (confirmed)

Each eligible passenger occupies one slot regardless of unit type or movement class. Assign passenger eligibility in Round 8.

### Lander capacity (initial playtest)

Use two passenger slots per lander for initial playtesting. With 2 AP and two legal exits a stationary craft can unload both passengers. This example does not set the lander’s AP budget.

### Lander destruction (confirmed)

Destroy every passenger still aboard immediately when the lander is destroyed, afloat or beached. Discard their frozen activations. Already unloaded units are unaffected by the transport loss itself. Preserve cargo secrecy and normal fog rules for casualty feedback.

### Reboarding (confirmed)

After unloading, the passenger cannot board any lander until its next activation starts. This applies to either initiator. Reaching the scheduled tick alone is insufficient if another group acts first. Lift the restriction at group start before the skip check. An available passenger-initiated pickup counts as an action. A genuine skip satisfies the wait, so a lander moving into range later may collect the passenger.

### Suppression (deferred)

Omit suppression from initial playtesting. [Revisit after testing overwatch](GAMEPLAY_CALLBACKS.md#suppression). No suppression effects or triggers are confirmed.

### Immobilization (deferred)

Omit immobilization as a separate status in initial playtesting. [Revisit after playtesting](GAMEPLAY_CALLBACKS.md#immobilization). Normal movement restrictions still apply.

### Electronic warfare (deferred to Round 8)

Review electronic warfare alongside detection and unit abilities in Round 8. Inclusion, effects and providers remain undecided.

### Additional temporary stat modifiers (deferred)

Omit additional temporary stat bonuses and penalties for initial playtesting. Existing cover, sonar, AP recovery and other confirmed effects remain unchanged. [Revisit after playtesting](GAMEPLAY_CALLBACKS.md#temporary-stat-modifiers).

## Round 5 — Victory and elimination

### Standard two-player victory (confirmed)

A player wins by completing capture of the opposing HQ or when the opponent has no living units and cannot produce any units. Either victory path suffices. Occupation alone is not capture.

### Production recovery (confirmed)

Count production capability if scheduled events or guaranteed income will enable production or deliver a unit under current conditions. A cooldown or temporary funding shortage alone does not eliminate a unitless player. Include [legal recovery through the player’s own actions](#recovery-through-player-actions-confirmed).

### Production dependent on enemy cooperation (confirmed)

Exclude production that can resume only through voluntary enemy cooperation. If an enemy stays on the sole factory through End or timeout, its owner has no units and only withdrawal could enable production, the owner loses. Apply normal occupation timing. Do not treat suspension as capture.

### Surviving units (confirmed)

Every living unit counts against elimination, including hidden, embarked, stranded, unarmed and automatically skipped units. Buildings and [undelivered orders](#automatic-deployment-confirmed) are separate. HQ capture and the permanent stalemate rule remain independent.

### Victory timing (confirmed)

Check victory once after each [batch of simultaneous scheduled events](#scheduled-events-before-activations-confirmed) before groups act, and separately after each group commits, including final occupation changes. Do not declare victory mid-group. Apply unit destruction immediately as usual. Check victory before permanent stalemate.

At group end, including automatic closure and timeout, stop at the first decided result in this order.

1. Resolve normal victory and elimination, including original HQ losses before production checks.
2. Resolve accepted surrenders together and check their results.
3. Resolve a unanimous negotiated draw among survivors.
4. Check permanent stalemate in the resulting position.

The tick limit applies only after all events and groups through the final tick have had their normal checks. A result reached earlier stands.

### Elimination announcements (confirmed)

When a result check eliminates a player and the match continues, announce only the eliminated player's identity to participants, for example “Red eliminated.” This applies even under fog. Do not supply a cause, attacker, location, hidden timestamp, asset details or casualty totals. Independent events remain subject to the recipient's visibility at the time. Apply the same limits to online notices, logs and shared-screen playback.

The notice does not reveal hidden units, update last-seen markers, refresh frozen countdowns or unlock post-match information. Participants may infer a connection to a recent event from the timing. A match-ending result uses the shared post-match summary.

### Simultaneous victory (confirmed)

If both players qualify at the same normal victory check, the sole player with a completed HQ capture wins. If both or neither completed HQ capture, declare a draw. [Simultaneous surrenders](#surrender-timing-confirmed) resolve separately in all match formats.

### Capture eligibility (confirmed)

All and only foot units may capture eligible buildings, including HQs. Other ground units may still occupy and suspend enemy buildings under normal rules. Individual movement classes remain for Round 8.

### Capture duration (confirmed)

Capturing an eligible building, including an HQ, requires two capture actions on separate activations. Extra AP cannot complete both actions in a single activation.

### Capture AP (confirmed)

Each capture action requires at least 1 AP and consumes all remaining AP, leaving no recovery discount. A 2 AP foot unit may move onto a building and use its last AP to begin capture.

### Capture progress ownership (confirmed)

The same foot unit must perform both capture actions on the building. Destruction erases its progress. A replacement starts from zero. If elimination of the owner makes the building neutral, preserve progress for the same surviving capturer holding that building without interruption. The second action is still due on its very next activation. Neutralization neither completes capture nor extends the deadline.

### Damage during capture (confirmed)

Nonlethal damage does not interrupt or reduce capture progress. A surviving capturer at 1 HP remains fully effective.

### Leaving during capture (confirmed)

Leaving the building immediately resets unfinished capture progress, including departure by boarding. Walking back does not restore progress. A valid undo of departure restores it alongside occupation and suspension.

### Consecutive capture actions (confirmed)

The same unit must perform the second capture action on its very next activation. If it finishes that activation without doing so, including by timeout, erase progress. Remaining on the building still maintains occupation. Count an available capture action in the meaningful-action check.

### Capture commitment and undo (confirmed)

Both capture actions stay private and pending until End or timeout. Normal undo dependencies apply. Undo restores the AP spent and removes the pending action. Apply committed progress, ownership transfer and any resulting vision changes at group end before checking victory. Undoing the second action does not waive the consecutive activation requirement. Departure or destruction before commitment erases unfinished progress, including a pending action. A completed transfer [removes undelivered orders](#orders-on-capture-confirmed).

### Capture warning (confirmed)

When the first action commits, warn the owner of any affected building even under fog. This limited exception reveals that capture began at that building. It grants no detection, targeting vision, identity, timeline entry or countdown for a hidden capturer. Do not warn on tentative actions.

### Free-for-all HQ loss (confirmed)

In a free-for-all with three or more players, eliminate the owner of a captured original HQ at the group-end victory check. Capture alone does not award the match while two or more players remain. Team rules are separate.

### HQ destruction (confirmed)

HQs cannot be destroyed. Attacks can still harm eligible units on the HQ tile. Define building-specific combat details in Round 7 without introducing HQ destruction.

### Free-for-all elimination (confirmed)

Apply both elimination paths in free-for-all. Eliminate a player upon capture of their original HQ or when they have no living units and no production capability. Apply the same timing, scheduled recovery and enemy cooperation rules as in two-player matches.

### Free-for-all unit removal (confirmed)

Immediately remove all surviving units of an eliminated player, including embarked units, from play and the schedule. End their overwatch and occupations. Resume released building countdowns under normal rules. Preserve fog and last-seen restrictions.

### Free-for-all elimination order (confirmed)

Resolve HQ losses first. Remove those players’ units and release occupied buildings before evaluating the remaining players for loss of all units and production. A funded factory released this way counts as recovery if it can produce.

### Buildings after free-for-all elimination (confirmed)

Buildings still owned by an eliminated player become neutral and inactive until captured. A building already transferred by completed capture is no longer theirs. [Uninterrupted partial capture](#capture-progress-ownership-confirmed) survives neutralization. [Clear remaining orders and reservations](#orders-on-elimination-confirmed) without a refund.

### Original HQ (confirmed)

Only capture of a player’s original HQ triggers HQ defeat. A former enemy HQ neither adds a defeat point nor protects the new owner from losing their original HQ.

### Free-for-all resources (confirmed)

Remove the eliminated player’s unspent resources without redistribution. [Discard committed funds for remaining orders](#orders-on-elimination-confirmed) as well.

### Free-for-all result (confirmed)

The last surviving player wins. If none survive a normal victory check, award victory to the sole player who completed a decisive original HQ capture at that check. If still tied, declare a draw. Zero survivors after [surrenders](#surrender-timing-confirmed) always means a draw.

### Team victory (confirmed)

The last team with at least one surviving member wins. Losing a teammate does not eliminate surviving members.

### Individual team elimination (confirmed)

Apply original HQ loss and the combined absence of living units and production capability to each player individually. A teammate’s surviving units or production alone do not prevent elimination.

### Eliminated teammate assets (confirmed)

Use the free-for-all elimination rules for a teammate’s assets. Remove their units, neutralize and deactivate remaining buildings and remove their unspent resources and [outstanding orders](#orders-on-elimination-confirmed). Surviving teammates inherit none automatically.

### Simultaneous team losses (confirmed)

If no team survives a normal victory check, the sole team with a decisive original HQ capture at that check wins. Otherwise declare a draw. If [surrenders](#surrender-timing-confirmed) leave no surviving team, declare a draw.

### Match length limit (confirmed)

Offer an optional simulation tick limit for a draw, disabled by default. It is independent of real-time turn timers. Both [permanent stalemate tests](#permanent-stalemate-confirmed) apply with or without a limit. Review configuration in Round 9.

### Final tick (confirmed)

Include the limit tick. Follow normal priority and victory checks through that tick, ending immediately on a decided result. If unresolved, declare a draw before advancing beyond the limit, even if the next event would skip past it. Assess [production capability independently of this deadline](#recovery-and-the-tick-limit-confirmed).

### Repetition (confirmed)

Repeated positions or action sequences do not trigger or entitle players to a draw. Existing permanent stalemate and tick limit rules still apply.

### Negotiated draws (confirmed)

A negotiated draw requires agreement from every surviving player, including each surviving teammate. Eliminated players do not vote.

### Voter eligibility at resolution (confirmed)

For each pending proposal, recheck unanimity among the current eligible voters when that proposal resolves. Use the latest choice received before input closes from each unchanged voter. Discard votes from eliminated players and replaced controllers. A replacement does not inherit the departing controller's vote. Missing votes and an empty electorate never imply consent.

Evaluate team surrender after normal eliminations, using the same surviving roster for all teams before applying the batch. Recalculate [replacement AI consent](#replacement-ai-surrender-votes-confirmed) for team surrender only. Evaluate negotiated draws among the survivors after surrenders. If the only dissenter has been eliminated, the remaining approvals can suffice. Voting interfaces, privacy and proposal lifetime remain for Round 9. Other AI voting behavior remains for Round 11.

### Draw agreement timing (confirmed)

A pending negotiated draw takes effect after group commitment only if normal victory and surrender checks leave the match unresolved and [all current survivors agree](#voter-eligibility-at-resolution-confirmed).

### Individual surrender (confirmed)

Allow voluntary individual surrender in duels and free-for-alls. Apply normal elimination, including the usual asset rules when play continues.

### Team surrender (confirmed)

Surrendering the whole team requires unanimous approval from all surviving teammates [at resolution](#voter-eligibility-at-resolution-confirmed). Eliminated teammates have no vote.

### Voluntary team departure (confirmed)

When a teammate voluntarily leaves without team surrender, AI takes over their existing position. Preserve units, assets, AP, initiative and the player’s fog restrictions. This is not elimination. Accidental disconnects remain for Round 9.

### Replacement AI surrender votes (confirmed)

While at least one surviving teammate is human-controlled, replacement AI agrees to team surrender when all surviving humans on that team agree. This rule applies only to team surrender.

### Last human team departure (confirmed)

If the last human voluntarily leaves a team without surrendering, AI continues playing that team. Having no human voters does not imply unanimous consent.

### Surrender timing (confirmed)

At End or timeout, resolve normal victory checks first. A decided result stands. Otherwise apply all accepted surrenders together, regardless of submission order, before any negotiated draw. Apply normal elimination rules and evaluate surviving players or teams once for the whole batch.

One surviving side wins. Zero surviving sides means a draw, even if one conceding side captured an original HQ earlier in the same group. HQ priority never carries into the surrender check. With multiple survivors, continue to negotiated draw resolution.

### Shared post-match summary (confirmed)

After the whole match ends, show all players the result, victory or draw reason, final tick and per-player totals for units destroyed, units lost, buildings captured, [resources earned](#resources-earned-confirmed) and [resources spent](#resources-spent-confirmed). Elimination alone does not grant access.

Keep one continuous row per player position across AI takeover. Combine the human and replacement AI statistics in that row and mark it with an AI takeover indicator. For example, two enemy units destroyed before handoff and three afterward give a total of five. Do not split controller subtotals.

### Casualty totals (confirmed)

Count each actually destroyed unit once as a loss for its owner. Credit the responsible player with a unit destroyed only for an enemy casualty. Friendly fire, including self-destruction, adds losses without kill credit. Attribute passengers destroyed with a lander to the same cause as the craft. Sinking an enemy lander with two passengers counts as three enemy units destroyed and three losses. Hidden casualties enter the shared totals only when the entire match ends.

Exclude surviving units removed because of elimination or surrender from both totals, including embarked units. A unit destroyed before elimination counts once and cannot be counted again on removal.

### Post-match scoring (confirmed)

Do not calculate an overall score. The summary reports the match result and individual statistics.

### Post-match placement (confirmed)

Show win, loss or draw alongside the shared statistics. Do not rank participants by order of elimination or other placements.

Assign the result by side. A side is one player in a duel or free-for-all and the whole team in team play. All teammates share their team's result, including members eliminated individually. A winning side receives a win and other sides lose. On a draw, all sides still in contention entering the deciding check draw, including those eliminated together by that check. Sides eliminated at earlier checks lose, even if those checks occurred in the same group.

For example, if Blue captures Red’s HQ and the two remaining players then both surrender, Red loses at normal victory resolution. The remaining two draw at surrender resolution.

### Post-match replay (confirmed)

After the entire match ends, players can replay the full match from each player’s viewpoint or an all-seeing view. During play, including after individual elimination, preserve fog restrictions. This leaves shared-screen handoff playback unchanged. Review controls in Round 9.

## Combined audit of Rounds 4 and 5

**Complete.** This review covered the written rules and worked scenarios, with no gameplay implementation or playtest results. Severity records the original risk. Confirmed resolutions are reflected in the rules above. Provisional values, playtest questions and later-round dependencies remain distinct.

### Critical

- **A1 — Confirmed.** [Every executed attack is permanent](#attack-commitment-confirmed). Free previews remain cancelable. Empty ground, a hidden hit and zero damage give the same attack undo outcome. Earlier dependent actions are covered separately in A4.
- **A2 — Confirmed revision.** [Permanent stalemate](#permanent-stalemate-confirmed) now includes provably permanent separation with no possible gameplay victory. Retain the all-skip test and the optional tick limit, off by default. Uncertain cases continue.
- **A3 — Confirmed.** [Resolve accepted surrenders together](#surrender-timing-confirmed) after normal victory and before negotiated draws. Zero survivors means a draw. Neither submission order nor earlier HQ priority breaks the tie.

### Major

- **A4 — Confirmed.** [Lock only dependencies](#undo-dependencies-confirmed), including required vision, positions, avoided effects and transfer participants. Independent actions remain reversible. Hidden effects cannot change undo options or explanations.
- **A5 — Confirmed.** [Group members start together](#group-activation-start-confirmed) and receive one owner-informed skip check before any action. A later opportunity cannot reopen a skipped activation. A lander may still initiate a later legal pickup with recovery applied once.
- **A6 — Confirmed.** [Timeout closes input](#end-undo-and-the-turn-timer-confirmed). Finish the accepted action and reactions before applying End once. No new order or undo is accepted at zero.
- **A7a — Confirmed.** [Batch simultaneous independent events before groups](#scheduled-events-before-activations-confirmed) and check victory once after the batch. Check separately after each group.
- **A7b — Confirmed.** [Buildings released at zero](#building-suspension-during-enemy-occupation-confirmed) with ownership unchanged rejoin normal priority among remaining actors on the release tick after result checks.
- **A7c — Confirmed.** [Group-end order](#victory-timing-confirmed) is normal victory, surrenders, negotiated draw, then permanent stalemate. The tick limit remains inclusive.
- **A8 — Confirmed.** [Recheck voters at resolution](#voter-eligibility-at-resolution-confirmed). Keep unchanged voters’ latest choices, discard obsolete votes and limit special replacement AI consent to team surrender. Private submission and proposal lifetime remain for Round 9.
- **A9 — Confirmed.** [Announce only the eliminated player](#elimination-announcements-confirmed) at the result check while play continues. Preserve normal event visibility, hidden casualties, markers and countdown privacy.
- **A10 — Confirmed.** [Retain accurate visible initiative](#inference-from-visible-initiative-confirmed) at normal refreshes. Timing inference is allowed. Hidden actions, AP breakdowns and cargo details stay private.
- **A11 — Confirmed.** [Keep partial capture](#capture-progress-ownership-confirmed) through neutralization for the same uninterrupted capturer. The next-activation deadline stands. Review neutral site access and building eligibility in Round 7.
- **A12a — Confirmed.** [Use the last legal stop](#forced-stops-after-passage-confirmed) across movement types. Charge outward entries only. The fallback triggers no additional sightings or reactions.
- **A12b — Confirmed.** [Blocked dive, surfacing or landing](#blocked-transitions-confirmed) costs 1 AP total including approach on hidden contact. Reveal, lock and keep the last legal state. No reaction for a failed state change.
- **A13a — Confirmed.** [Declare landing within a move](#landing-during-movement-confirmed), including the last AP, or from overhead with at least 1 AP. Successful landing leaves 0 AP. Existing transit and fallback rules apply above the facility.
- **A13b — Confirmed.** [Diving and surfacing](#diving-and-surfacing-confirmed) alone do not trigger overwatch. Later movement steps still do when eligible.
- **A13c — Confirmed.** [Transition sightings](#sightings-during-transitions-confirmed) use the normal five-second pause and lock. Simultaneous overwatch replaces that pause.
- **A14 — Confirmed.** [Require visibility of the chosen bridge surface](#bridges-initial-playtest). The deck blocks overhead observation through it. Sonar along the channel still works. Test equal elevations and oblique crossings.
- **A15a — Confirmed.** [Only ground units suspend operations](#building-suspension-during-enemy-occupation-confirmed). A beached lander or parked aircraft holds the slot without imposing suspension. Repair eligibility still depends on the provider.
- **A15b — Confirmed for initial playtesting.** [Parked aircraft on urban terrain](#urban-cover-initial-playtest) receive 25% direct and indirect cover if placement permits. No ground movement class is assigned.

### Minor

- **A16a — Confirmed.** [Count actual casualties](#casualty-totals-confirmed), including passengers, as losses. Credit enemy kills only. Exclude administrative removals from both totals.
- **A16b — Confirmed.** [Show one continuous player row](#shared-post-match-summary-confirmed) with an AI takeover indicator. Round 6 defines [earnings](#resources-earned-confirmed) and [net spending](#resources-spent-confirmed).
- **A16c — Confirmed.** [Assign outcomes by side](#post-match-placement-confirmed). Teammates share results. A draw includes all sides entering the deciding check, even simultaneous losses. Earlier eliminated sides lose.
- **A17 — Documentation corrected, no rule change.** The simultaneous-win callback combined mutually exclusive outcomes. It now separates playable cases from the synthetic tie. Early terrain and naval notes refer to the later decisions. The roadmap distinguishes confirmed topic status from provisional numbers.

### Playtest

- **P1 — Pickup incentive.** At tick 8 a visible speed-125 enemy splits a speed-150 lander and speed-100 passenger. With a fresh 2 AP passenger and normal delay 12, a lander-paid pickup freezes 0, so unloading at 20 gives 21. Hidden and absent enemies both give the grouped passenger 6 and a return at 26. Passenger-paid boarding in that group gives 29. This rewards a visible interruption without distinguishing hidden from absent. Compare deliberate scouting, approaching one tick early and repeated pickups after genuine skips before revising the timing.
- **P2 — Existing tradeoffs.** Empty-route undo can scout for free, indirect area fire and repair cycles can prolong play, and route avoidance counts defenders rather than expected damage. Use existing callbacks before revising balance. Protect hidden information even when tests permit strategic inference.

### Checks with determinate answers

- A pending capture is lost to boarding or lethal friendly splash before commitment. Nonlethal damage does not cancel it. Undo of legal departure restores progress. Undo of the second capture followed by timeout misses the deadline. Only a committed start warns the owner, without granting sight. Paying all AP at tick 8 with normal delay 12 gives tick 20.
- One player controls a group. A successful capturer is alive at commitment, so normal play cannot simultaneously eliminate that player for having no units or complete an opposing HQ capture. Keep the confirmed fallback. Multiple enemy HQs can fall to the same group. Remove HQ losers and release occupations before testing production. Three frozen ticks released at 10 give 13. A decisive result at 120 beats a limit of 120, an event at 121 cannot, and a jump from 118 to 122 still draws at the boundary.
- Boarding cancels pending or armed overwatch without refund. A pickup cannot itself trigger another shot. A passenger cannot chain transfers before activating. An already legal passenger-initiated boarding is itself a meaningful action, so a voluntary wait cannot be labeled an automatic skip. A true skip uses full savings once. Hidden passengers die with their craft without casualty feedback. Full replay and totals remain locked until the whole match ends.
- Recalculated timer budgets, cooldowns and ceiling, first turns, 6/8/9 attacks in 72 ticks, movement tables and minimums, shore and bridge costs, sight heights, cover, rounding, repairs, pauses, transport examples and radii. No arithmetic errors found. Radius 2 covers 13 tiles and radius 4 covers 41. Values labeled for testing remain provisional.

### Dependencies for later rounds

Use the [roadmap](PLANNING_ROADMAP.md) for the remaining economy, building, unit, multiplayer, map, AI and presentation choices. Round 6 applies the income, supply and queue decisions to guaranteed recovery, including blocked deployment. Round 13 covers how to establish permanent separation conservatively with the final rules.

## Round 6 — Economy and resources

### One currency (confirmed)

Use one spendable currency for all economic purchases. AP remains separate. [Repairs](#repair-resource-cost-confirmed) still cost only the provider’s AP.

For [production recovery](#production-recovery-confirmed), check affordability in that currency. Sufficient funds alone cannot overcome an unusable producer or a deployment that depends on enemy withdrawal. [Test recovery and spending choices](GAMEPLAY_CALLBACKS.md#one-currency-and-production-choices).

### Income sources (confirmed)

The player's HQ supplies baseline income. [Controlled buildings and resource tiles](#non-hq-income-sites-confirmed) provide additional income. Review former HQ functions in Round 7.

The baseline comes from the HQ, so [building suspension](#building-suspension-during-enemy-occupation-confirmed) applies. An enemy ground unit remaining there at End or timeout suspends operations without capturing the HQ. When checking [recovery](#production-dependent-on-enemy-cooperation-confirmed), exclude income that requires a voluntary enemy withdrawal. Test [denial of HQ income](GAMEPLAY_CALLBACKS.md#hq-income-and-recovery) separately from HQ capture.

### Income timing (confirmed)

Each source pays on its own activation in [normal initiative order](#same-tick-priority-confirmed). Recurring income stays outside the [independent event batch](#scheduled-events-before-activations-confirmed). A later source cannot fund a purchase earlier on the same tick. Future guaranteed income can still count toward recovery before it arrives.

For example, if an enemy acts first and commits occupation of a due HQ, the HQ freezes at zero before it can pay. If the HQ pays first, later occupation leaves that payment intact. Apply the existing [release rule](#building-suspension-during-enemy-occupation-confirmed) for unchanged ownership. [Test both orders](GAMEPLAY_CALLBACKS.md#income-and-initiative).

### Automatic income (confirmed)

Credit each eligible source’s payment exactly once at the start of its activation, before checking for meaningful actions. Collection costs 0 AP and requires no input. Use the updated balance for that check. If no meaningful action is available, skip normally and retain the payment. Undoing a later order, End and timeout cannot reverse or repeat collection.

For example, a source paying 30 raises a balance of 70 to 100. If the source has an otherwise legal action costing 100, the player may now choose it. If it has no actions, it skips and the owner retains the 100.

### Income and AP savings (confirmed)

Unused AP shortens an income source’s cooldown. Pay the full amount at each eligible activation, even after waiting or an automatic skip with all AP unspent. Saving AP can therefore increase income over time. [Occupation](#building-suspension-during-enemy-occupation-confirmed) still freezes a building’s remaining ticks without skips, additional discounts or payments. First activations still use the full speed-adjusted delay.

For illustration, a source paying 30 starting at tick 12 with a normal delay of 12 pays 90 through tick 36 at full delay (12, 24, 36). If saving all AP reduces the delay to 6, it pays 150 (12, 18, 24, 30, 36). These numbers illustrate the [incentive to wait](GAMEPLAY_CALLBACKS.md#income-and-initiative). Round 7 will set building budgets, cooldowns and the size of the recovery discount.

### Non-HQ income sites (confirmed)

Include both capturable income buildings and separately controlled resource tiles. Both pay the same currency under [source activation timing](#income-timing-confirmed). Gaining control alone triggers no payment.

Apply existing [occupation](#building-suspension-during-enemy-occupation-confirmed) and [foot capture rules](#capture-eligibility-confirmed) to income buildings. [Compare both kinds of site](GAMEPLAY_CALLBACKS.md#income-buildings-and-resource-tiles).

### Resource tile control (confirmed)

Control requires a [committed claim](#resource-tile-claim-confirmed) and the same eligible unit to remain on the resource tile. An empty tile has no controller. Departure or destruction of the holder leaves no lasting claim and does not claw back previous payments.

After the last living unit is destroyed, its owner cannot rely on continued presence for future tile income. At the [normal result check](#victory-timing-confirmed), still consider available funds, other guaranteed income and pending production. Do not resolve elimination mid-group.

### Resource tile eligibility (confirmed)

Ground units can control land resource tiles. Surface vessels can control water resource tiles. A [surfaced submarine](#submarine-states-confirmed) qualifies on water. A submerged submarine, airborne or parked aircraft, embarked passenger or beached lander cannot hold a site. Holding a ground slot or qualifying as a ground target alone does not confer control.

Apply eligibility to the occupied surface. A vessel below a bridge does not hold its deck. Review placement on overlapping surfaces in the map round. [Test land and water control](GAMEPLAY_CALLBACKS.md#income-buildings-and-resource-tiles).

### Resource tile claim (confirmed)

An eligible unit on a resource tile can claim it with one deliberate action requiring at least 1 AP and spending all remaining AP. This leaves no AP for further actions or cooldown savings. Arrival alone gives no control. A legal claim counts in the [opening check for meaningful actions](#group-activation-start-confirmed). A pending claim follows normal undo dependencies. A valid undo restores the AP spent. Commit the claim at End or timeout before checking victory, provided the claimant still qualifies and holds the tile. A pending claim pays nothing. [Normal timeout rules](#end-undo-and-the-turn-timer-confirmed) allow no new claim after input closes.

For example, a tank arriving with 0 AP can block the ground slot but must wait for another activation to claim. With 2 starting AP and normal delay 12, claiming at tick 8 after moving or from a stationary start gives tick 20 in both cases. [Test pending claims](GAMEPLAY_CALLBACKS.md#income-buildings-and-resource-tiles).

### Claim continuity (confirmed)

The same eligible claimant must remain continuously on the site. Departure, boarding, loss of eligibility such as diving or beaching, destruction or removal ends the claim immediately. Returning or replacing the holder, even in the same group, requires a fresh claim. Only a valid undo of the departure or state change restores the prior claim. Apply existing [undo dependencies](#undo-dependencies-confirmed) and privacy rules. A pending claim also fails if the claimant loses eligibility or leaves before commitment.

[Forced fallback](#forced-stops-after-passage-confirmed) after actually leaving does not restore control. A blocked first step that never leaves the site preserves it. [Test holder changes](GAMEPLAY_CALLBACKS.md#income-buildings-and-resource-tiles) across movement types.

### Initial resource tile control (confirmed)

Every resource tile starts unclaimed, including tiles with an eligible starting occupant. Apply the normal claim cost and commitment rules on or after that unit’s first activation. No map placement grants an initial tile claim or a tile payment. This leaves starting building ownership separate.

### Resource tile payments (confirmed)

The holder is the income source. Use its own activation, speed and AP recovery. A tile has no separate activation. Claiming spends all remaining AP, so the first payment arrives at the holder’s next activation after its full delay if the claim still stands. A fresh claim after control is lost follows the same rule. Payments already credited stand even if the holder later leaves, dies or loses eligibility.

At [group start](#group-activation-start-confirmed), credit all eligible holders once before checking any member for meaningful actions. Unselected and automatically skipped holders pay normally. A unit in a later group on the same tick must wait for its group. Switching, undo and timeout never repeat payments. Preserve the usual result checks.

For example, claiming at tick 8 with normal delay 12 gives a first payment at 20. At the provisional 50% maximum discount, saving all AP then gives another at 26. Spending all AP instead gives 32. [Test speed and grouping](GAMEPLAY_CALLBACKS.md#income-buildings-and-resource-tiles).

### Resource tile visibility (confirmed)

Show an opponent a committed claim only while that opponent detects the holder. Seeing the terrain alone is insufficient. When detection ends, remove live claim information and apply the ordinary [last-seen marker rule](#losing-sight-of-an-enemy-confirmed) without retaining claim status. Unknown control must look the same whether the site is empty or secretly claimed when the observer cannot tell the difference.

Keep pending claims and reversible departures private. Respect event-time visibility in logs and shared-screen playback. A claim grants no additional detection, targeting or countdown refresh. [Test concealed holders](GAMEPLAY_CALLBACKS.md#income-buildings-and-resource-tiles).

### Opponent financial privacy (confirmed)

Keep balances and transactions private from opponents throughout play. Show no payment, purchase, commitment or refund amounts or financial notices to them, including in logs and local playback. Preserve ordinary visibility of events on the board. Players may estimate funds from visible actions, claims, known prices and [initiative](#inference-from-visible-initiative-confirmed). Hidden activity grants no extra cue.

Elimination does not unlock financial information. Show [earned and spent totals](#shared-post-match-summary-confirmed) after the entire match ends. [Compare opponent views](GAMEPLAY_CALLBACKS.md#income-and-initiative).

### Team resource transfers (confirmed)

Each player keeps an individual balance. Allow voluntary transfers between surviving teammates. Teammates cannot spend each other’s balances directly. Count funds already received when checking [individual elimination](#individual-team-elimination-confirmed). A possible future gift depends on voluntary help and cannot guarantee recovery. [Unspent funds](#eliminated-teammate-assets-confirmed) still disappear on elimination without redistribution.

A completed payment belongs to the recipient. If the sender is eliminated, it stays with the recipient. If the recipient is eliminated, their remaining unspent balance disappears under the same rule. A controller change preserves the position’s balance and any used transfer allowances. [Test team recovery and last-minute transfers](GAMEPLAY_CALLBACKS.md#team-survival).

### Transfer commitment (confirmed)

An accepted teammate transfer immediately debits the sender and credits the recipient in one irreversible transaction. The sender can no longer spend those funds. Apply [normal dependency locks](#undo-dependencies-confirmed) to necessary earlier actions, preserving unrelated undo. A preview or rejected transfer moves no funds. End and timeout never repeat or reverse a payment.

The recipient can use the new balance at the next legal opportunity without gaining an activation. Evaluate recovery at the [normal result check](#victory-timing-confirmed), including money already received. A transfer never interrupts a group or triggers a separate victory check.

### Transfer opportunities (confirmed)

The sender may initiate a transfer during any of their own unit or building groups already open for input, between actions and before End or expiry. It uses the existing group timer. A transfer opportunity alone cannot prevent an automatic skip, reopen a group or create a handoff. No orders during another player’s group, reactions or automatic event resolution. Apply the same timing to AI.

### Transfer cost (confirmed)

Charge no fee or AP. Credit the full amount debited. No actor loses actions or changes its cooldown by sending or receiving funds. Sending 20 from 200 to a teammate with 80 leaves 180 and 100. Combined funds remain 280. Transfers add neither earnings nor [spending](#resources-spent-confirmed).

### Transfer limits (confirmed)

Allow one accepted transfer to each other surviving teammate per active group. Require a positive amount no greater than the sender’s currently available funds. Exclude funds already spent or committed. The sender may transfer the entire available balance. Recheck it after each transaction.

A preview or rejected attempt uses no allowance. Switching actors or undoing an unrelated action cannot reset it. A new playable group has a fresh allowance even on the same tick. [Test split payments and repeated attempts](GAMEPLAY_CALLBACKS.md#team-survival).

### Teammate financial visibility (confirmed)

During their own input windows, surviving players can see the available balances of surviving teammates. Only sender and recipient get transaction details for a transfer. Other teammates may infer changes from balances. They receive no itemized purchases, orders or payment history for another player.

Settlement is immediate, even when the recipient is waiting. Keep financial updates out of the neutral Waiting indicator and local handoff. Present received transfers privately when the recipient regains control. Do not disclose hidden activation timing. Preserve [opponent privacy](#opponent-financial-privacy-confirmed) and the normal post-match summary. [Test shared-screen and online views](GAMEPLAY_CALLBACKS.md#team-survival).

### Upkeep (initial playtest)

Charge no recurring maintenance costs for units or buildings during initial playtesting. No upkeep deductions, debt or shortage penalties apply. Use full guaranteed payments when [checking recovery](#production-recovery-confirmed). Revisit upkeep after [testing standing armies and income leads](GAMEPLAY_CALLBACKS.md#standing-armies-without-upkeep).

For illustration, with 60 available and no other spending, two guaranteed payments of 20 reach 100. If a unit costing 100 can be produced and deployed, the temporary shortage alone cannot eliminate that player.

### Supply budget (initial playtest)

Start each player at **24 supply**. Buildings can raise that player’s capacity up to **200 total**. These initial playtest values replace the fixed cap in 6.23 following revision 6.26a. Units use different amounts of that capacity. Supply is a limit on the army a player can maintain alongside the single spendable currency. It generates no recurring bill and cannot be sent as money. Assign individual weights in Round 8.

Count living units against their owner’s budget, including [embarked, hidden, stranded and skipped units](#surviving-units-confirmed). Boarding and unloading leave the passenger’s supply usage unchanged. Transport slots remain a separate limit. Destruction or removal frees the affected units’ supply once. [Test composition and transport](GAMEPLAY_CALLBACKS.md#weighted-supply).

For example, an illustrative bonus of 16 at capacity 192 raises usable capacity by 8 to 200. Decide individual building contributions in Round 7. Recheck [production recovery](#production-recovery-confirmed) against supply, including a reserved order that cannot deploy.

### Supply reservation (confirmed)

Reserve the full unit weight immediately upon accepting a production order. Include the [waiting order](#production-capacity-initial-playtest). Available supply equals the current cap less living unit usage and existing reservations, with a minimum of zero. Require the full weight to fit at acceptance. Previews and rejected orders create no reservation.

For illustration, with a budget of 24 and living units using 20, accepting one order of weight 4 leaves zero available. A second producer cannot commit the same 4. [Test competing orders](GAMEPLAY_CALLBACKS.md#weighted-supply). [Full payment](#production-payment-confirmed) accompanies reservation.

### Supply release (confirmed)

An order that survives an interruption keeps its full reservation, including while deployment is blocked. When [capacity permits deployment](#over-cap-deployment-confirmed), convert the reservation into living unit usage once on deployment, with no second capacity charge. Removing the order without deployment releases its supply once, independently of any currency refund. A reservation alone does not establish [production recovery](#production-recovery-confirmed).

For example, with 20 supply in living units and 4 reserved, deployment leaves 24 in living units. Removal instead leaves 20 in use. Review [stranded reservations](GAMEPLAY_CALLBACKS.md#weighted-supply) when deciding order interruption, cancellation access, ownership changes and blocked deployment.

### Building supply (confirmed)

An owned, intact supply building contributes even while under [committed enemy occupation](#building-suspension-during-enemy-occupation-confirmed). This exception grants no activation or income while suspended. Losing ownership or destruction removes its contribution. A neutral building supplies nobody. A completed capture transfers the contribution with ownership at group commitment before result checks, provided the building remains intact.

Recalculate each player's cap from the base and all qualifying contributions, limited to 200 for initial testing. For example, a single illustrative +8 building gives 32 from a base of 24. Occupation preserves 32. Capture reduces the old owner to 24 and adds the bonus to the new owner subject to the ceiling. [Test supply changes](GAMEPLAY_CALLBACKS.md#weighted-supply).

### Over-cap deployment (confirmed)

If living unit usage plus all reservations exceeds the current cap, keep living units and accepted reservations. Pause **all** deployments until total usage fits. A single order fitting by itself is insufficient. No new order may exceed available capacity. Equality permits otherwise legal deployments because conversion uses no extra supply. Losing capacity alone neither cancels orders nor destroys units. Operational producers continue work on active orders at the normal rate. Finished orders keep the active slot and block the queue. [Occupation](#production-during-occupation-confirmed) still freezes work independently.

For example, with 26 living supply and 4 reserved, a cap drop from 32 to 24 leaves 30 committed, 6 over. Freeing 6 brings usage to 24 and lifts this restriction. With the same cap, accepting a new order weighing 2 requires freeing 8 in total. [Test over-cap recovery](GAMEPLAY_CALLBACKS.md#weighted-supply) with no living units. Apply [retry timing after groups](#deployment-retries-after-groups-confirmed) and [same-batch eligibility](#deployment-within-a-batch-confirmed) when usage fits again.

### Voluntary order cancellation (confirmed)

A player may cancel any of their undelivered orders, including waiting orders, unfinished production and finished orders awaiting deployment. A canceled order is removed and [releases its supply](#supply-release-confirmed) once. This grants no ability to remove a deployed unit. See [commitment](#cancellation-commitment-confirmed) and [full refunds](#voluntary-refunds-confirmed).

For example, with 28 reserved in seven orders weighing 4 each and capacity 24, canceling one leaves 24 reserved. This clears the supply restriction for the remaining six, subject to normal deployment conditions. [Test access when no units remain](GAMEPLAY_CALLBACKS.md#weighted-supply).

### Cancellation access (confirmed)

Allow the owner to cancel any surviving undelivered order in any of their own playable groups. An available cancellation counts as a meaningful action at every operational producer, even if the order belongs to another producer. It does not by itself keep other actors from skipping, reopen a skipped activation or grant input outside the owner’s turn. An occupied producer stays suspended.

For example, a unitless player with full supply can use an operational factory’s activation to cancel a surviving order elsewhere, even at an occupied facility. Check for a legal opportunity to cancel and a usable path to delivery before counting this as recovery. Neither the offer to cancel nor the resulting supply release alone proves recovery. [Test cancellation-only turns](GAMEPLAY_CALLBACKS.md#weighted-supply).

### Cancellation commitment (confirmed)

Previewing cancellation is free and reversible. Show the affected order, progress lost, supply released and the full prepaid price to be returned. An accepted cancellation removes the order immediately and irreversibly. Release supply and apply the refund once, making them available for otherwise legal actions during the same group. Preserve [ordinary dependency locks](#undo-dependencies-confirmed) and unrelated undo.

At expiry finish an accepted cancellation exactly once. A preview alone changes nothing. Canceling even the last order triggers no mid-group victory check. Reevaluate recovery at the normal result check. [Test same-group replacement](GAMEPLAY_CALLBACKS.md#weighted-supply).

### Cancellation AP cost (confirmed)

Canceling an order costs 0 AP and has no cooldown effect on any actor. For example, a tank with 1 AP may still attack after the player cancels an unrelated production order. No previously spent AP is returned by cancellation.

### Production payment (confirmed)

Require the full price and [available supply](#supply-reservation-confirmed) at acceptance, including waiting orders. Deduct the price and reserve supply together exactly once. Previews and rejected orders consume neither. Committed money cannot be spent again or transferred. No further payment is due at production start, completion or deployment.

For example, from 150 available, accepting an order costing 100 leaves 50. Losing future income does not defund that order. [Test competing purchases](GAMEPLAY_CALLBACKS.md#prepaid-production). Recovery still depends on a viable route to deployment.

### Production order commitment (confirmed)

A production preview is free and cancelable. Once accepted, a purchase is irreversible, even in the same group. A player changing plans must use [voluntary cancellation](#voluntary-order-cancellation-confirmed) with its normal consequences. Apply [dependency locks](#undo-dependencies-confirmed) to required prior actions and preserve unrelated undo. A timeout discards a preview and leaves an accepted purchase intact. [Compare purchase and cancellation](GAMEPLAY_CALLBACKS.md#prepaid-production).

### Voluntary refunds (confirmed)

Voluntary cancellation returns the full amount originally paid at every stage, including while finished and waiting for deployment. Credit it immediately and exactly once alongside supply release. All production progress is lost. No AP is restored. [Capture](#orders-on-capture-confirmed) and [destruction](#orders-on-destruction-confirmed) also refund the full price.

With 150 available, buying for 100 leaves 50. Canceling restores 150. The player can spend or [transfer](#transfer-limits-confirmed) available funds under normal rules. A potential refund can aid recovery only through a legal cancellation and a viable remaining path to deployment. Never count both an order and its refund in the same path. [Test refund cycles](GAMEPLAY_CALLBACKS.md#prepaid-production).

### Production purchase timing (confirmed)

Place a new order only during the producing building’s own activation while operational. Count an apparently legal purchase in its meaningful-action check after [automatic income](#automatic-income-confirmed). Earlier payments can fund a purchase. Later payments cannot reopen a skipped activation. Keep [voluntary cancellation](#cancellation-access-confirmed) available in the owner’s other playable groups without granting a purchase there.

For example, canceling an old order during a tank group at tick 8 returns funds immediately. If the factory is due at 12, the owner must wait for its activation to place a replacement. [Occupation at tick 10](#building-suspension-during-enemy-occupation-confirmed) freezes 2 ticks remaining. [Test missed opportunities](GAMEPLAY_CALLBACKS.md#prepaid-production).

### Production purchase AP (confirmed)

Each accepted order costs exactly 1 AP from the producer together with its prepaid price and supply reservation. Require all three for acceptance. Previews and rejected orders cost no AP. Voluntary cancellation returns money and supply but never refunds the spent AP. Further actions require sufficient remaining AP and must be otherwise legal.

For example, an illustrative 2 AP producer accepting and canceling an order has 1 AP remaining. A replacement order can use that last AP if capacity permits. [Test repeated purchases](GAMEPLAY_CALLBACKS.md#prepaid-production). Building AP budgets remain for Round 7.

### Production capacity (initial playtest)

Each producer supports one active order and one prepaid waiting order. The waiting order makes no progress while waiting. Both require [1 AP each](#production-purchase-ap-confirmed), full payment and reserved supply upon acceptance during the producer's own activation. Either can be canceled under the same rules. No other player can queue an order out of turn. [Test a full queue](GAMEPLAY_CALLBACKS.md#prepaid-production).

For illustration, a producer with 2 AP, 150 available and 6 supply free can accept an order costing 100 and weighing 4 followed by one costing 50 and weighing 2. Both slots are full, with 0 AP, 0 funds and 0 supply available. Individual prices and AP budgets remain open.

### Queue advancement (confirmed)

Keep a finished but undeployed order in the active slot, including when deployment is blocked by supply or an exit. No waiting order can progress or bypass it. Immediately promote a surviving waiting order when the active order deploys or is removed. Preserve its original payment and supply reservation. Promotion costs no additional AP, triggers no activation and grants no progress from time spent waiting. A suspended producer stays suspended.

If both orders are removed together, neither survives to advance. Canceling only the waiting order leaves the active order untouched. [Test a blocked queue](GAMEPLAY_CALLBACKS.md#prepaid-production) and recheck deployment paths that require canceling the first order.

### Production duration (confirmed)

Measure active work in elapsed operational simulation ticks from entry into the active slot. No progress occurs in real time during a group. Building AP savings, skips and activation frequency do not accelerate the work. Completion is an [independent scheduled event](#scheduled-events-before-activations-confirmed). Process simultaneous completions together before any group, with a single result check after the full batch. Assign unit-specific durations in Round 8.

An uninterrupted 8-tick order started at 12 finishes at 20, before an enemy group can occupy the producer at 20. A producer activation at 18 or 24 does not change that finish. [Compare same-tick effects](GAMEPLAY_CALLBACKS.md#victory-without-hq-capture).

### Automatic deployment (confirmed)

Deploy a completed order automatically in its completion batch if the producer is operational, total supply fits and a legal exit is available. No additional player input or producer activation is required. Convert the reservation to living unit usage, advance the queue and include the new unit in the result check after the entire batch. Resolve no victory check between completion and deployment.

A finished order still awaiting deployment occupies the active slot and remains cancelable. It counts only as a possible [production recovery path](#production-recovery-confirmed), never as a living unit on the board. Apply the [full first activation delay](#newly-produced-units-confirmed) once the unit actually deploys. Apply [contested exit priority](#contested-deployment-confirmed) for a shared exit. Specific spawn locations belong to Round 7.

### Deployment retries after groups (confirmed)

When a group clears a blocker for an existing finished order, retry automatically in the following simulation tick’s independent event batch, even if no actors are due then. Use committed outcomes, including changes in occupancy, available supply and producer suspension. Undo cannot trigger a retry. Same-tick groups still act before the retry. Recheck eligibility and whether the order still exists. Never deploy twice or add a retry beyond the inclusive final tick.

An unchanged blocker or a scheduled attempt alone cannot establish [production recovery](#production-recovery-confirmed) or defeat [permanent stalemate](#permanent-stalemate-confirmed). Evaluate the path to an actual deployment. [Test reblocking and the final tick](GAMEPLAY_CALLBACKS.md#prepaid-production).

### Deployment within a batch (confirmed)

Apply the tick's independent changes together, including production completions. Evaluate finished orders against the resulting board, producer status, ownership and supply before placing any units. Include previously blocked orders newly eligible from these changes. An order removed in the batch cannot deploy. Resolve competing placements, apply deployments and check victory once after the whole batch. Never let event listing order determine eligibility or insert a result check between these steps.

This differs from [a group clearing a blocker](#deployment-retries-after-groups-confirmed) after the batch has finished. [Test both directions of a supply change](GAMEPLAY_CALLBACKS.md#victory-without-hq-capture) on the completion tick.

### Contested deployment (confirmed)

When eligible orders compete for a single available exit and cannot both deploy, the earliest production completion takes priority. Resolve equal completion ticks using the [seeded tie priority](#same-tick-priority-confirmed) with the match seed, current batch tick and each producer’s stable ID. Producer speed does not break this tie. Use the same rule across owners. Preserve fog and never identify a hidden competitor through a priority message.

An unsuccessful order keeps its original completion tick, active slot, prepayment and supply reservation while waiting. Resolve all placements before the batch result check. [Test repeated contention](GAMEPLAY_CALLBACKS.md#prepaid-production). Decide how to use multiple legal exits in Round 7.

### Production during occupation (confirmed)

At [committed enemy occupation](#start-of-occupation-confirmed), freeze both orders without removing either. Preserve remaining work, prepaid funds, reservations, queue positions and any finished order’s original completion tick. No work, deployment or automatic refund occurs during suspension. [Voluntary cancellation elsewhere](#cancellation-access-confirmed) remains available. A promoted waiting order stays frozen.

If released under unchanged ownership, resume the exact remaining work alongside the independently preserved building activation countdown. An 8-tick order started at 12 and suspended from 15 to 23 has 5 ticks left and finishes at 28. A finished order released by a group retries in the [next tick’s batch](#deployment-retries-after-groups-confirmed), even if the building reactivates at zero ticks on release. Apply [same-batch eligibility](#deployment-within-a-batch-confirmed) for independent changes. Undoing a reversible departure restores suspension without advancing time. [Test interrupted production](GAMEPLAY_CALLBACKS.md#occupation-without-capture).

### Orders on capture (confirmed)

On completed capture at group commitment, remove all undelivered orders at that producer together, including an active, finished or waiting order. Discard progress and release the former owner’s reservations exactly once. No promotion, delivery or queue transfer takes place. Apply the [change in building supply](#building-supply-confirmed) and order removal before the result check. An undone capture leaves the suspended orders intact.

For example, a finished order weighing 4 and a waiting order weighing 2 release 6 for the former owner. The capturer receives an empty producer without the former owner's private order details. [Test the transfer](GAMEPLAY_CALLBACKS.md#prepaid-production).

Refund the full price originally paid for each removed order to the former owner, regardless of stage, before checking victory. With 10 available and orders costing 100 and 50, the former owner reaches 160. This can enable production elsewhere. [Original HQ loss](#free-for-all-elimination-order-confirmed) still takes priority and unspent funds disappear on elimination. No player receives an intervening opportunity to spend or transfer them.

### Orders on destruction (confirmed)

When a producer is destroyed, remove both undelivered orders together, discard progress, release their supply and immediately refund the full prepaid prices to the owner once. This includes finished orders still waiting. Do not promote the waiting order or leave a pending delivery. Remove any building supply bonus. Evaluate the resulting position at the normal result check. [HQs remain indestructible](#hq-destruction-confirmed). Round 7 defines building-specific destruction rules.

A deployed unit is no longer an order. Destruction of its former producer grants no refund for that unit, even if the same attack also destroys the unit. [Test destruction before and after deployment](GAMEPLAY_CALLBACKS.md#prepaid-production).

### Orders on elimination (confirmed)

When eliminating a player, including by surrender, clear all their remaining orders, progress, delivery attempts and supply reservations. Discard the committed funds without refund or redistribution. An inactive neutral building has no inherited production. Preserve any [uninterrupted partial capture](#capture-progress-ownership-confirmed) on that building. [AI takeover](#voluntary-team-departure-confirmed) preserves the position instead.

Apply this only to orders still owned at elimination. Earlier captures, destruction or voluntary cancellation already settle their own refunds. Remove the resulting unspent balance without double counting. No survivor inherits a payment or receives a new spending window. [Test simultaneous capture and elimination](GAMEPLAY_CALLBACKS.md#hq-loss-in-free-for-all).

### Recovery through player actions (confirmed)

At a normal production check after original HQ losses and released occupations, count a viable path to deploying at least one unit under current conditions. The owner may use legal actions and guaranteed events, including cancellation, full refunds, freed reservations, available money, guaranteed income, producer AP and activation opportunities. Evaluate the option without taking actions automatically. Recheck at subsequent result checks as conditions change.

A funded order must have a viable path through its queue, supply limit and deployment exit. A scheduled attempt that cannot succeed provides no recovery. At zero units no resource tile can still generate income for its former holder. Exclude voluntary help from others, including an enemy or teammate moving aside or a promised transfer. Count funds already received. Never use a canceled order for delivery as well as a refund.

For example, an occupied producer holds a 100-cost order. The owner has no units, no available money or future income and an operational second producer with a clear exit and 1 AP on its next activation. If supply fits, canceling the first order and buying for 100 at the second permits survival. A minimum cost of 101 leaves no recovery without another path. [Test blocked orders and replacements](GAMEPLAY_CALLBACKS.md#victory-without-hq-capture). A choice to wait does not establish permanent stalemate.

### Recovery and the tick limit (confirmed)

Assess whether production recovery is possible under the gameplay rules without truncating the test at the optional draw deadline. Apply the [inclusive tick limit](#final-tick-confirmed) normally to actual play. Never advance beyond it or grant early delivery.

For example, at 118 with a limit of 120, a viable funded delivery at 121 protects the unitless owner from elimination. If no result occurs through 120, draw then without deploying at 121. [Test a late order](GAMEPLAY_CALLBACKS.md#match-length-and-stalling).

### Recovery at a shared exit (confirmed)

An open legal exit counts under current conditions even when a competing order is scheduled to use it. Do not eliminate a player by forecasting the outcome of a future contest. Apply [contested deployment priority](#contested-deployment-confirmed) when deployment occurs and reassess all players after the batch. If the only exit is then blocked and only voluntary help would reopen it, that path no longer protects the owner. Preserve [elimination notice privacy](#elimination-announcements-confirmed).

A pending deployment that can make an action possible defeats the all-skip test. A futile retry alone does not. Apply [permanent separation](#permanent-stalemate-confirmed) separately, considering whether any feasible deployment or later action could enable victory. [Test competing recoveries](GAMEPLAY_CALLBACKS.md#prepaid-production).

### Starting funds (deferred to Round 8)

Set the default starting balance alongside unit prices and supply weights in Round 8. No amount is selected. The examples in this round do not set opening funds or unit prices. [Compare purchases, transfers and first payments](GAMEPLAY_CALLBACKS.md#opening-funds-and-income).

### Income amounts (deferred to Round 8)

Set all HQ, income building and resource tile payouts alongside unit prices and starting funds in Round 8 after Round 7 establishes building cooldowns. No amounts or ratios have been chosen. Compare payments per activation and [time to afford a replacement](GAMEPLAY_CALLBACKS.md#opening-funds-and-income) across actual speed, AP use and automatic skips.

### Economy settings (initial playtest)

Allow one match-wide starting balance. Credit that amount separately to each player at match start, before first activations. Individual balances and supply budgets remain distinct. Use standard source payouts with no match income override. Set default amounts in Round 8 and review the allowed starting values and setup controls in Round 9. [Test opening options](GAMEPLAY_CALLBACKS.md#opening-funds-and-income).

### Resources earned (confirmed)

The [post-match summary](#shared-post-match-summary-confirmed) counts actual income paid by the player’s HQ, controlled income buildings and claimed tiles. Exclude starting funds, incoming transfers and refunds. Each payment counts once for the player who received it at the time, including across controller changes. Elimination leaves earlier earnings intact. [Test earned totals](GAMEPLAY_CALLBACKS.md#post-match-statistics).

For example, starting at 100, receiving 30 from the HQ, 20 from a tile and 40 from a teammate, then spending and recovering 100 through cancellation leaves 190 available and 50 earned.

### Resources spent (confirmed)

For each player, count accepted purchase costs minus actual refunds. Include prepaid orders outstanding at match end and those [discarded on elimination](#orders-on-elimination-confirmed) without refund. Exclude teammate transfers and removal of unspent balances. Starting resources and supply reservations are not purchases. Count each charge and refund once across AI takeover. [Test net spending](GAMEPLAY_CALLBACKS.md#post-match-statistics).

For example, two orders costing 100 and 50 give 150 spent. Canceling the second leaves 100 spent. If capture refunds the first, net spending falls to 0. If elimination discards the first order directly, spending stays at 100.

### Multiple income sites (initial playtest)

Each eligible site pays its full amount regardless of the number of other sites controlled. Apply no diminishing returns or limit on paying sites for initial playtesting. [Test income growth](GAMEPLAY_CALLBACKS.md#income-and-initiative) alongside AP recovery, holder speed and supply growth before adding limits.

### Comeback assistance (initial playtest)

Use existing recovery options without extra payments or temporary income bonuses for falling behind. Players can use remaining income, voluntary refunds, teammate transfers already received and AP-only repairs for surviving units. Keep the [production recovery test](#recovery-through-player-actions-confirmed) unchanged. [Test late recovery and incentives to sacrifice units](GAMEPLAY_CALLBACKS.md#opening-funds-and-income).

## Round 6 summary and audit handoff

**Scheduled review complete. Audit pending.** The [roadmap](PLANNING_ROADMAP.md#round-6--economy-and-resources) links each topic to the detailed rules. This handoff lists the decisions and checks to revisit when the audit is requested.

### Confirmed rules and revisions

- **6.1–6.15.** One currency. The HQ, income buildings and eligible tile holders pay automatically before skip checks. Saved AP accelerates full payments. Ground units on land and surface vessels on water claim initially unclaimed tiles using all remaining AP. The same holder must stay continuously. Opponents need detection to see a claim and receive no financial details.
- **6.16–6.21.** Individual balances. Surviving teammates may transfer available funds once per recipient per active group during existing input, immediately and irreversibly without fees or AP. Teammate balances are visible during the viewer’s own input, transfer details only to participants.
- **6.22–6.28.** Reserve weighted supply on acceptance until deployment or removal. Intact buildings retain their bonus under occupation. Above cap, work continues but all deployment pauses. 6.26a supersedes the fixed budget proposed in 6.23.
- **6.29–6.39.** An accepted purchase spends 1 producer AP and the full price on that producer’s activation. Voluntary cancellation is available in any own playable group and prevents skips at operational producers. It refunds the full price and releases supply immediately without restoring AP. Neither action can be undone. Blocked orders hold the active slot until deployment or removal.
- **6.40–6.47.** Operational ticks determine completion. Deploy after other independent changes and before the single batch result check. A group clearing a blocker permits a retry next tick. Earliest finish wins a contested exit, then seeded producer priority. 6.42 starts the full first delay at deployment. Occupation freezes work and preserves both orders.
- **6.48–6.54.** Capture and destruction clear and fully refund undelivered orders. Elimination and surrender discard remaining commitments. Recovery can use guaranteed income, legal cancellations and replacements without voluntary help. Resolve exit contention at deployment and evaluate capability independently of the optional draw deadline.
- **6.55–6.61.** Earned resources are generated income. Spending is accepted costs minus refunds. Transfers affect neither statistic. Preserve one player row across takeover.

### Provisional playtest choices

Start with 24 supply per player and allow buildings to increase capacity to 200. Use one active and one prepaid waiting order per producer. Apply one configurable starting amount equally to individual balances, standard payouts from every eligible source, no recurring upkeep and no extra comeback bonus. Other economy examples are illustrative. The unit AP recovery example of 50% does not set the building discount.

### Deferred dependencies

- Round 7 sets building AP, cooldowns, recovery discounts, supply contributions, former HQ functions, timing after ownership changes, producer eligibility, legal exits and placement among multiple exits.
- Round 8 sets unit weights, prices and build durations alongside all income amounts and starting funds. Retest opening purchases and recovery using those values.
- Rounds 9–10 cover setup controls, valid amounts, multiplayer details and map placement. Rounds 11–13 cover AI, presentation, deterministic resolution and conservative stalemate checks. See the relevant [roadmap entries](PLANNING_ROADMAP.md#round-7--buildings-and-base-development).

### Checks reserved for the Round 6 audit

These are review prompts, not findings or new rules.

1. Trace [zero-unit recovery](GAMEPLAY_CALLBACKS.md#victory-without-hq-capture) with blocked exits, a frozen order, full reservations, cancellation-only activations, queued replacements and no voluntary help. Distinguish an available win, futile retries, voluntary stalling and [permanent separation](GAMEPLAY_CALLBACKS.md#match-length-and-stalling).
2. Check same-tick occupation release, capture, loss of capacity, blocked retries and contested exits at the final tick. Include original HQ removal before production checks, and distinguish independent changes from group commitments.
3. Check [both order slots](GAMEPLAY_CALLBACKS.md#prepaid-production) through completion, cancellation, destruction and neutralization. Watch for duplicate refunds, lost reservations, stale deliveries, cancellation after the last AP and a hidden blockage revealed through economic controls.
4. Check [teammate transfers](GAMEPLAY_CALLBACKS.md#team-survival), hidden turns, takeover, timeout and [net statistics](GAMEPLAY_CALLBACKS.md#post-match-statistics). Test last-minute transfers of refunds before defeat and repeated cancellation prompts.
5. Distinguish rule conflicts from playtest risks. Track [fast holders and idle income sources](GAMEPLAY_CALLBACKS.md#income-and-initiative), [supply growth and delayed deployments](GAMEPLAY_CALLBACKS.md#weighted-supply), concentration of funds and [opening recovery](GAMEPLAY_CALLBACKS.md#opening-funds-and-income).

## Next rounds

Pause here. The next review is the Round 6 consistency audit when requested. Round 7 remains unstarted.

After clarification, prepare the game design document, technical architecture and staged implementation plan for review.
