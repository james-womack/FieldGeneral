# Scheduling and initiative

[Index](../INDEX.md) · [R1](../rounds/01.md) · [R2](../rounds/02.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [R8](../rounds/08.md) · [R10](../rounds/10.md) · [Maps](maps.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Initiative tests](../playtesting/initiative.md) · Built by [Simulation](../architecture/simulation.md), [Hidden information](../architecture/information.md), [AI architecture](../architecture/ai.md), [Tests](../architecture/delivery.md)

## Delay

Units and buildings share a chronological tick schedule. Each has speed, cooldown and a next activation. Faster actors activate proportionally more often before rounding. At speed 100 full expenditure gives base cooldown.

    delay = max(1, ceil(base cooldown × 100 / speed × (1 − discount)))
    discount = maximum discount × remaining AP / starting AP

Combine first, round up once, discard the fraction. Saving all AP gives the maximum discount on Wait or automatic skip. **Provisional** unit maximum 50%. Units use base cooldown 12 with [individual speeds](roster.md#movement-and-tempo). [Income sources](economy.md#payments) also benefit from AP savings.

**7.3 provisional** All buildings use speed 100, base cooldown 12 and maximum discount ⅓. With [2 AP](activation.md#building-budgets), spending 2 / 1 / 0 gives 12 / 10 / 8 ticks. This never speeds up [queue work](production.md#queue).

First activations use zero discount. Starting units and buildings count from tick 0. There is no opening round. [New construction](buildings.md#construction) and [capture](buildings.md#capture) start full building delays at completion. **Revision 6.42** starts the full first delay for new units at [actual deployment](deployment.md#batch), superseding production completion.

## Tick order

1. Enter the earliest due tick. Resolve simultaneous independent scheduled changes as one batch before actors, including production completions and [eligible deployments](deployment.md#batch) after other changes. If events occurred, check victory once after the entire batch even if no actors are due. Stop on a result.
2. Resolve actor groups on that tick with a separate [result check](victory.md#result-order) after each, including on the final tick. Building actions and recurring income use initiative.
3. Default to descending speed, including hidden actors. Only at equal tick and speed derive priority independently from match seed, scheduled tick and stable actor ID. Identical inputs must reproduce the same order. Keep the match seed hidden during play, including from AI, whose [own seeds](ai.md#seeds-and-replays) are separate (**11.5**). [Map seeds and random starts](maps.md#random-maps) never use or reveal it (**10.27**). Priority can vary across ticks without guaranteed alternation. Adding a hidden actor cannot reorder visible actors, with one exception. **Decided at stage 1** A [group](#groups) that starts with a hidden actor can bring a visible member forward, past an opponent's actor that its player cannot see. Splitting the group there would reveal that actor.

## Groups

**[B9](../reviews/round-6-audit.md#2-same-tick-order)** extends consecutive visible unit groups to include buildings. Group consecutive visible actors with the same tick and controller across both types within one player position. Preserve visible opponent priority and show each handoff. Members retain separate AP and movement budgets. Switch between eligible units and buildings, even starting with a slower member. Share one [deadline](commitment.md#deadline) and one set of [transfer allowances](economy.md#transfers). Record choices for deterministic replay.

A hidden enemy between members waits until the group ends on that tick, then acts if still eligible. One ahead of the whole group retains priority. Forecast, selection, switching and undo match the absent-enemy case for an intervening hidden actor. Revealing it mid-group neither splits nor restarts the group.

**Start all members together**, even unselected ones. Later groups on the tick have not started.

1. Restore budgets, expire old overwatch, lift [reboarding waits](transport.md#timing) and credit [all paying buildings](economy.md#payments) and [eligible holders](economy.md#claims) once into the same player balance.
2. Check each member once on that common opening position for apparently meaningful legal actions using owner information only. Include capture, claim and boarding where available. Exclude Wait. See [transfers](economy.md#transfers) and [cancellation](production.md#cancellation) for player commands.
3. Automatically skip any actor without an apparent action. Brief yellow owner-only highlight, full AP saving. A skipped actor cannot act until next activation even if opportunities open. Others can still act on it legally. If all skip, close automatically with normal group-end checks.

### Rest

**Revision 12.17** adds to step 3. A player can set any of their units or buildings to Rest. It then skips even with a legal action, saving all AP as Wait does.

- Check Rest at the group opening, after payments. If every member rests or skips, the group closes automatically. Resting members count toward the opening member count of the [turn timer](commitment.md#deadline) like any other member (**[M7](../reviews/round-12-audit.md#findings)**). Like a fully skipped group, it gives no window for [cancellation](commitment.md#deadline) or [transfers](economy.md#transfers), starts no [disconnect pause](multiplayer.md#disconnects) and gives opponents no cue.
- If the group stays open for other members, a resting member that had an apparent action in the opening check can be woken there and act normally with full AP. One without an action has skipped as usual and cannot (**[M7](../reviews/round-12-audit.md#findings)**). Setting Rest during its own activation saves its remaining AP and can be reversed until End or timeout.
- It wakes by itself when it is damaged, when it is a producer and one of its own orders finishes or is removed, or when an enemy it did not detect at its last activation comes into its own detection. Use owner information only. With [fog off](multiplayer.md#match-settings) use its normal detection, as for overwatch (**[M7](../reviews/round-12-audit.md#findings)**). Capture or [occupation](buildings.md#occupation) also ends Rest.
- **[M2](../reviews/round-12-audit.md#decisions)** It also wakes when an enemy in its side's sight could attack it or enter its tile to [occupy](buildings.md#occupation) it on that enemy's next activation, and could not at the actor's last activation. Judge this as the [threat map](interface.md#previews-and-overlays) does, from the owner's information only, with [one shared calculation](../architecture/information.md#previews-and-threats). Hidden enemies never wake it, and nothing hints at them.
- **[M1](../reviews/round-12-audit.md#decisions)** The opening check ignores Rest in two cases, so the group opens if an action is available. While a player has no living units, all their buildings ignore it, which keeps [recovery](victory.md#recovery) in reach. A unit due to finish a [capture](buildings.md#capture) or [Engineer job](buildings.md#construction) ignores it too. [Unloading](transport.md#transfers) a resting passenger ends its Rest.
- The owner can set or wake at any time, on a shared device only while in control. This is a private preference, not a queued order. It changes nothing before the actor's next group opening.
- **Provisional** If a player has had no playable group for 24 ticks, their next group ignores Rest in the opening check, so it opens if any member has an apparent action. Nobody can lock themselves out.
- Rest is a choice, so a resting actor with a legal action still counts as able to act for [permanent stalemate](victory.md#draws) and [recovery](victory.md#recovery). Resting never renews [overwatch](overwatch.md#reaction).
- Only the owner and teammates see it. [Takeover AI](ai.md#takeover) ignores it and leaves it set for a returning player.
- **[P16](../playtesting/initiative.md#presentation-tradeoffs)** tracks time saved and forgotten units.

Only the active controller issues gameplay commands. Actor orders require an eligible actor. No other player can issue orders or queue them for a future turn. The same restriction applies to AI. Finish an action and all pauses before switching. Simulation stays on this tick through actions, undo and real-time delays. Resolve remaining groups before advancing.
