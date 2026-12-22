# Movement, routing and contact

[Index](../INDEX.md) · [R1](../rounds/01.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R8](../rounds/08.md) · [R9](../rounds/09.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Movement tests](../playtesting/movement.md) · Built by [Simulation](../architecture/simulation.md), [Hidden information](../architecture/information.md)

## Steps

Use square tiles. Each step moves one tile north, east, south or west. Diagonal neighbors require at least two steps and may require a detour. Apply [terrain and elevation](terrain.md) per step. Ground units may pass through their own and [teammates'](multiplayer.md#allied-access) ground units at normal cost (**9.3**). One ground unit may stop per tile. See [buildings](buildings.md), [air](aircraft.md), [sea](naval.md) and [landers](transport.md) for other occupancy.

With the full movement allowance intact a ground unit may spend it all on one otherwise legal step costing more than the allowance for normal 1 AP. No bypassing terrain or elevation restrictions. Set minimum allowances per mobile class. **Provisional** foot 2, wheeled 3, tracked 3. See [individual allowances](roster.md#movement-and-tempo). [Revisit all movement after testing](../playtesting/movement.md).

## Routing

Edit or cancel previews freely. Start without extra confirmation for [1 AP](activation.md#actions). Use only visible information and [last seen terrain](visibility.md#observation), including visible overwatch coverage. Hidden threats never change suggestions.

- **Avoid overwatch** starts on each match and persists per player across units and activations. Toggle freely to recalculate the same destination. Off minimizes cost. On prefers affordable unexposed routes, then minimum cost. If no affordable route avoids exposure, warn and minimize distinct visible defenders covering entered tiles, then cost. Count repeated crossings once per defender.
- Break remaining ties by fewest steps, fewest turns, then map north, east, south, west at first difference regardless of camera rotation.
- Add, move or remove ordered waypoints or draw exact steps for one move. Preserve constraints on toggle. Optimize unconstrained portions using whole-route exposure and cost. With avoidance on, warn but allow legal exposed manual routes.
- For over-budget manual routes apply the costly-step exception first. Offer the last affordable legal stop along that path, skipping friendly-occupied transit tiles. Never shorten automatically.

## Sightings

Check acting-side sightings every step and on takeoff, touchdown, diving, surfacing and successful unloading even without horizontal movement. On first seeing each enemy during a move, alert on it, permanently lock the entire action including prior steps, and pause movement and timer for up to five seconds. Simultaneous sightings share one pause. Later new enemies pause again. During an AI's turn this and the contact pause scale with [AI speed](ai.md#pace) (**[L5](../reviews/round-11-audit.md#findings)**). Reappearance of the same one does not. Transitions within a move share sighting history and lock the move.

**Revision 12.33** makes five seconds the longest pause, replacing a fixed length. After 1 second (**provisional**) the moving player can [continue early](presentation.md#motion). No other prompt, stopping or rerouting during a pause. Without input, automatically resume the clock and original clear route with normal movement costs and no extra AP, even on last AP. [Overwatch](overwatch.md#reaction) replaces that step's pause if fired. Sightings alone add no reaction. Loss of sight or switching cannot undo the lock.

## Contact and fallback

A hidden blocker ends the move at the last legal stop. Spend 1 AP total even on a blocked first step. A blocked first step spends no movement points. Charge only outward steps entered, including occupied transit tiles. Reveal even a concealed blocker to the mover, apply the sighting alert, pause and lock, then restore normal [observation](visibility.md#observation). With AP left, reroute using remaining movement, attack, use a legal ability or end early for recovery.

Across domains, if passage left no legal stop at contact, fall back to the last legal position and state, including origin if necessary. Keep outward sightings and reactions. This correction costs nothing, grants no return vision and triggers no sightings or reactions. Resume observation at the final position.

Diving, surfacing and landing require vacant submerged, surface and ground slots respectively. Known occupancy prevents the transition. Hidden occupancy leaves preview and eligibility unchanged. On failure apply contact and fallback, 1 AP total including approach, or 2 AP for a [dive](naval.md#navigation). Only actual approach reactions occur.
