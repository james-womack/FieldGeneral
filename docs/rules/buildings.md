# Buildings, occupation and capture

[Index](../INDEX.md) · [R2](../rounds/02.md) · [R3](../rounds/03.md) · [R4](../rounds/04.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R7](../rounds/07.md) · [Victory tests](../playtesting/victory.md)

## Occupation

One ground unit can coexist with its own building. Any ground unit able to reach an unguarded enemy building may occupy it regardless of capture ability. A defending ground unit blocks entry. HQs are indestructible. Eligible units there can still take damage. See [shared targets](combat.md#targeting).

At End or timeout after accepted actions finish, begin occupation only if an enemy ground unit remains. Crossing or a temporary stop neither suspends nor locks undo by itself. A parked aircraft or beached lander holds the ground slot but cannot suspend or capture. No new placement, landing or repair rights. A physical [exit blockage](deployment.md) is separate.

- Suspend operations without changing ownership. Owned intact [supply bonuses](supply.md) persist. Freeze exact activation ticks, no skips, savings or accumulated activations. Freeze [production](production.md#interruption) separately.
- Departure or destruction releases suspension. With unchanged ownership resume stored ticks. Departure alone permits normal undo, restoring occupation and exact ticks. No ticks pass during the group.
- If already due, preserve zero. If still released, same owner and eligible after the group or batch and result checks, insert once among remaining actors that tick by normal speed and seeded priority. No interruption, repeated activation or extra tick. A released producer can count toward recovery before acting.

## Capture

Only foot units capture eligible buildings including HQs. The same unit must use two separate consecutive activations. Each action requires ≥1 AP and spends all remaining AP, no recovery saving. A legal capture counts for skip checks.

Both actions stay private and pending until End or timeout. [Normal undo](commitment.md) removes the pending action and restores AP. At commitment apply progress, ownership, [order removal](production.md#interruption), [supply](supply.md) and resulting vision before checking victory. Warn the owner on committed start even under fog, identifying the building alone. No detection, targeting vision, identity, timeline or countdown disclosure.

- Nonlethal damage leaves progress intact. Destruction or departure including boarding immediately erases unfinished and pending progress. Returning or substituting a unit cannot restore it. Valid departure undo restores progress and suspension.
- After committed start, finish on that unit's very next activation or erase progress, including after undo of the second action followed by timeout. Staying still maintains occupation.
- [Neutralization](victory.md#elimination) preserves the same surviving capturer's uninterrupted progress and original deadline.

[Round 7](../rounds/07.md) covers building-specific functions, neutral access, ownership changes and placement.
