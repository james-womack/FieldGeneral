# Movement, terrain and routes

[Testing register](../GAMEPLAY_CALLBACKS.md) · [Index](../INDEX.md)

[Engineer clearing](../rules/buildings.md#construction) — Compare a forest screen or swamp crossing before and after clearing, including newly exposed observers, approach time and permanent loss of cover. Test a missed follow-up, departure undo and timeout on each step. Check elevation and four activations to clear then build.

## [Movement](../rules/movement.md)

| Concern | Compare or observe |
| --- | --- |
| Standing review | Revisit **all current and future movement rules after playtesting**. Compare classes on open ground, roads, rough terrain, climbs and mixed routes. Include repeated moves, AP savings, fallback and path choice. Track arrival, unexpected stops and reach prediction. |
| Sightings | Reveal multiple enemies together versus on later steps. Compare threat recognition, pause fatigue, expected stopping and no reroute. Verify one pause per new sighting step and automatic continuation on last AP. |
| Transitions | Test takeoff, touchdown, unloading, diving and surfacing with new sightings. Check shared history, whole-action lock, no extra reactions and interception replacing the alert pause. |
| Probing | Compare low and high AP contact, including blocked first step, rerouting and marker transition. Use concealment surviving adjacency, beyond ordinary forest cover. Check a blocked first step stays locked even if the blocker disappears right away. Check for scouting by collision. |
| Passage | Compare empty and secretly blocked exits after friendly transit on land, underwater, surface and air where possible. Match previews with and without blocker. Check free preview cancellation, automatic clear-route completion, exact restoration on clean undo, last legal stop on contact, outward costs and effects only, locked move and no return vision. |
| Costly steps | Compare slow and fast wheeled units on repeated uphill swamp and mixed paths. Check whether full-budget exception erases speed differences. |
| Minimums | Race slowest classes on roads, plains, urban, swamp and mixed approaches. Compare foot 2 vs 3 on forest and mountain, wheeled 2–4 on road detours, tracked vs wheeled at equal budgets. Track objective arrival, variety and expected reach. |

## [Routing](../rules/movement.md#routing)

| Concern | Compare or observe |
| --- | --- |
| Avoidance | Compare direct exposed path and affordable detour, then add concealed coverage. Verify previews unchanged. Check players notice default detour cost before a second move and remembered settings across units and handoffs. |
| Forced exposure | Compare crossing one strong defender twice with a cheaper route past two weak defenders. Check warning, counted defenders and preference versus expected damage. |
| Ties | Compare shorter zigzag and longer straighter route, then equal steps. Rotate and mirror a northeast path. Check fixed direction bias and manual corrections. |
| Manual paths | Compare waypoint and drawn routes through a gap and visible lane. Toggle twice. Preserve constraints, warn and optimize free portions. Track editing time, errors and AP expectations. |
| Shortening | Overshoot a route. Occupy last affordable stop with ally then hidden enemy. Check proposed endpoint, privacy and acceptance before changes. |

## [Terrain](../rules/terrain.md)

| Concern | Compare or observe |
| --- | --- |
| Road dominance | Offer exposed forest road detour versus plains with and without overwatch. Track rushes and wheeled advantage. Compare replacing forest or plains after reload. |
| Height | Put high road beside low mountain. Repaint mountain as road, save and reload. Check independent height and terrain interpretation. |
| Urban defense | Compare infantry and vehicles on plains, forest and urban terrain. Track attacks to dislodge and viable counters. |
| Variety | After testing nine land types and one water type, compare winter or ruins variants and a shallow shortcut against open routes. Weigh new tactics against learning cost. |
| Landing access | Put beach beside coastal desert. Compare one defended beach and several dispersed approaches. Check cost prediction, landing recognition, viable attacks and map validation needs. |
| River access | Compare large vessels in a narrow bridged river versus wide channel. Track inland dominance and relevance of width. |

## [Bridges](../rules/terrain.md#bridges)

| Concern | Compare or observe |
| --- | --- |
| Chokepoints | Compare defended and open spans with a flanking beach. Try foot and wheeled crossings under overwatch. Measure viability of crossing and transport. |
| Layers | Navigate under a tank, stop opposing units on separate surfaces. Inspect from multiple angles. Check owner recognition, path tracking and selection. |
| Approaches | Race tracked and wheeled units. Compare one-level and two-level banks in both directions. Check mapmakers predict vehicle exclusion and rush potential. |
| Sight vs fire | Move under a tank, then add a channel scout. Check marker changes, sight along water, legal channel fire and blocked through-deck shots despite spotting. |
| Surface and splash | Reveal deck alone then water. Compare equal elevations and oblique sight. Blast both directions with hidden occupants. Verify target choices, cross-deck halving and no leaks. Test submarine observation from deck, air, underneath and sonar. |
| Destruction | After testing, simulate retreat demolition with sole crossing versus alternate bridge or beach. Track stranding, access, delays and stalemate. Review rebuilding and occupants on both surfaces before adoption. |
