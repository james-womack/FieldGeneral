# Teams, voting, surrender and takeover

[Index](../INDEX.md) · [R5](../rounds/05.md) · [R6](../rounds/06.md) · [R9](../rounds/09.md) · [R10](../rounds/10.md) · [Maps](maps.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Victory tests](../playtesting/victory.md) · [Allied tests](../playtesting/victory.md#allied-access) · Built by [Online play](../architecture/online.md), [Saves, replays and maps](../architecture/storage.md), [Hidden information](../architecture/information.md), [Data files](../architecture/content.md), [Tests](../architecture/delivery.md), [Ending checks](../architecture/endings.md), [Simulation](../architecture/simulation.md)

## Teams

**9.1** Teams are fixed before the match and never change. No mid-match diplomacy, pacts or betrayal in any mode.

**9.2** Surviving teammates share all live sight, including each other's own units and buildings, [Radar](lines.md#radar), [sonar](naval.md#detection) and temporary reveals. A teammate's detecting unit or building can [spot](lines.md#detection) for direct or indirect fire. [Overwatch](overwatch.md#stance) still needs the defender's own detection. Fog, markers, [last seen maps](visibility.md#observation) and forecasts follow this shared sight. An enemy already seen by a teammate causes no new [sighting](movement.md#sightings). A player's contribution ends on elimination.

**9.10** Allow any split of two to eight players into two or more teams, including uneven ones. The lobby marks uneven teams. No automatic compensation.

**9.11** Each player has one of eight unique colors. In team play add a shared team marker on units, buildings and the timeline. See the [emblems, borders and color settings](interface.md#players-and-teams) (**12.8–12.9**).

### Allied access

**9.3** Pass through teammates' [ground units](movement.md#steps) and [vessels](naval.md#navigation) like your own, never stopping in an occupied slot.

**9.4** Ground units may cross and stop on a teammate's building. They garrison it and fill its ground slot, but never [suspend or capture](buildings.md#occupation) it. A teammate's unit filling a slot blocks [landing](aircraft.md#landing) and [exits](deployment.md#exits) like any other occupant, without counting as a guaranteed clearance for [recovery](victory.md#recovery). [Deployment](deployment.md#exits) onto a teammate's building remains excluded.

**9.5** Aircraft may [land](aircraft.md#landing) at a teammate's operational Airfield or [Carrier](aircraft.md#carrier) under the normal rules. Each aircraft keeps its owner, countdown and turns. Elimination neutralizes the Airfield and leaves a teammate's parked aircraft in place, able to take off but not repair there.

**9.6** Every [repair](health.md#repairs) provider may treat teammates' units, and Engineers may repair teammates' buildings, under the normal limits. The provider's owner spends the AP on their own turn. No permission needed.

**9.7** Teammates' [transports](transport.md#transfers) may carry your units under the normal rules. Only the passenger's owner can start boarding an allied craft, on that unit's activation. Only the craft's owner unloads. An AI owner follows the passenger's [marked destination](ai.md#teamwork) (**11.30**), which can also be set after [AI takes over](ai.md#takeover) the craft (**[L9](../reviews/round-11-audit.md#findings)**).

**9.8** When a player is eliminated, teammates' passengers and aircraft aboard their craft are removed with it. Remove them before testing the remaining players for [living units and production](victory.md#elimination). Count this as administrative removal, not a [loss](results.md#totals).

### Teammate information

**9.9** In online play surviving teammates watch each other's turns live, including moves that can still be undone. They also see [stances](overwatch.md#stance), pending captures, [claims](economy.md#claims), [cargo](transport.md#cargo), [aircraft aboard](aircraft.md#carrier) and [Engineer jobs](buildings.md#construction). Rules that keep these private mean private from opponents.

- Undone moves disappear from the live view and leave nothing in logs. Teammates sharing a device use the [quick handoff](visibility.md#playback) instead.
- Show a teammate's turn in place of **Waiting**. Hidden enemy turns keep the neutral screen.
- [Purchases, orders and transfers](economy.md#privacy) keep their Round 6 privacy, even while watching.
- **11.28** Teammates can send each other a few [signals](ai.md#teamwork), including to and from AI.

## Match settings

**9.15** The host may turn [fog of war](visibility.md) off before the match. On by default and locked once the match starts. Off shows all units, buildings and the full timeline to everyone. [Balances and orders](economy.md#privacy) stay private. **[H10](../reviews/round-9-audit.md#decisions)** [Cargo](transport.md#cargo) and [aircraft aboard a Carrier](aircraft.md#carrier) also stay hidden from opponents, including their timeline entries, so hidden turns and [Waiting](visibility.md#forecast) still apply to them.

**9.16** With fog off every enemy counts as spotted, including submerged, stealthy and forest units. Weapon eligibility, range and [solid obstruction](lines.md#obstruction) still apply. [Overwatch](overwatch.md#stance) still needs the defender's own normal detection. **[H8](../reviews/round-9-audit.md#findings)** Every tile counts as visible for area fire. Seeing an enemy never causes a [sighting](movement.md#sightings). [Radar](lines.md#radar) and [sonar](naval.md#detection) scans reveal nothing new, so they are unavailable and never prevent a skip.

**9.17** All settings are shown in the lobby and lock at match start, except the [turn timer](commitment.md#deadline). All [connected](#votes) surviving human players together can change or disable it mid-match, starting with the next group. A change never affects a running timer.

**9.18** Turn timer presets. Base seconds cover the first unit or building in a [group](commitment.md#deadline), bonus seconds each extra one.

| Preset | Base | Bonus |
| --- | ---: | ---: |
| Fast | 30 | 15 |
| Standard, default | 60 | 30 |
| Slow | 120 | 60 |
| Custom | Chosen | Chosen |
| Off | — | — |

**9.19** Starting money presets, the same for every player: Low 400, Standard 800 (default), High 1,600 or a Custom whole amount from 0. All values provisional.

**9.20 provisional** [Tick limit](victory.md#draws) presets, based on 12 ticks per standard full-AP activation. Playtesting will determine proper match lengths. Show ticks left under the same per-observer freezing as [countdowns](visibility.md#forecast), so the counter never reveals hidden turns.

| Preset | Activations | Ticks |
| --- | ---: | ---: |
| Off, default | — | — |
| Short | 40 | 480 |
| Medium | 80 | 960 |
| Long | 160 | 1,920 |
| Custom | — | Chosen whole number, minimum 300 |

**9.21** No unit or building bans initially. Every match uses the full [roster](roster.md) and [facilities](buildings.md#facilities). Revisit after playtesting.

## Disconnects

**9.22** Online play continues until the missing player's next playable group, or the current one if they drop during it. The match then pauses, for 2 minutes by default. The host sets the length in the lobby, locked at match start.

**9.23** When the pause runs out, AI takes the [existing position](#surrender), always as [Normal and Balanced](ai.md#takeover) (**11.35–11.36**). A player who reconnects after that takes back control at their next playable group. **[H6](../reviews/round-9-audit.md#findings)** Reconnecting during the pause resumes the same group at once.

Limits against abuse:

- **9.26** The pause is one total per player for the whole match. Unused time carries over to a later drop. Reconnecting never refills it. Once it is used up, any later drop hands over to AI at once.
- The [turn timer](commitment.md#deadline) freezes during the pause and resumes with the time left. No fresh timer, AP, undo or [transfer allowance](economy.md#transfers), including after AI takeover or return.
- Accepted actions finish and stay committed. Dropping cannot cancel a shot, reveal or loss.
- A returning player sees only what their position could see. AI actions stand and cannot be undone after return.
- Show everyone who is disconnected from the moment they drop, on any turn. The pause itself uses the neutral [Waiting](visibility.md#forecast) screen, without naming whose turn it is. **[H5](../reviews/round-9-audit.md#findings)** Never show opponents when a pause starts or how much a player has used. Show them AI takeover or return of control only at a normal [forecast refresh](visibility.md#forecast). The [fixed wait](ai.md#pace) for AI matches starts and stops only after that (**[L3](../reviews/round-11-audit.md#findings)**).
- Disconnecting never avoids a result. The match counts for the original player as in [results](results.md#summary).

**9.25** If the host leaves or drops, the match continues under the same rules as for any other player, including [surrender on leaving](#surrender) (**[H13](../reviews/round-9-audit.md#decisions)**). Pass host duties to another player. Hidden information stays protected on a dedicated server.

**Revision 13.21** adds an exception for a match that a [player hosts](../architecture/online.md#who-runs-a-match), replacing the promise in 9.25 and 9.30 there. The computer running a match must hold everything, so the host's computer could reveal or change anything in it, including notes, votes, AI plans and results. After a [host change](../architecture/online.md#when-the-host-leaves) this applies to the new host, and a player who also runs the relay could open the stored copy (**[N2](../reviews/round-13-audit.md#decisions)**). The game never shows any of it, and the lobby tells everyone before they are Ready. A [dedicated server](../architecture/online.md#who-runs-a-match) keeps the full protection.

## Saves

**9.30** An online match saves itself after every group commits. No reloading of earlier turns. **[H2](../reviews/round-9-audit.md#findings)** A match that freezes mid-group also saves that group exactly as it stands, including accepted actions, AP, undo and time left. **[H5](../reviews/round-9-audit.md#findings)** Saving gives no visible cue. It resumes when all surviving human players return. **[H14](../reviews/round-9-audit.md#decisions) provisional** Once 24 hours have passed since play stopped, those present can instead agree to let AI fill the empty places. Show each missing player as **Replaced by AI** from then on and in the [results](results.md#summary). An absent player can later [take back control](#disconnects). A resume restores used pauses, overrides and proposals. Stored saves keep hidden information out of players' reach on a dedicated server, and are [encrypted](../architecture/online.md#who-runs-a-match) against casual opening when a player hosts (**revision 13.21**).

**9.37** Matches on one device, alone or shared, also save automatically after every group commits. **[H15](../reviews/round-9-audit.md#decisions)** They save each permanent action mid-group as it happens, with the AP and turn time left, so quitting never takes back a shot or reveal. On a shared device, resume behind the [Ready screen](visibility.md#playback). Resume only from the latest save, with no manual saves or reloading of earlier turns.

**9.31** When no human from a surviving side is connected, freeze the match at once and keep the save. Disconnect pauses do not run while it is frozen. **[H16](../reviews/round-9-audit.md#decisions) provisional** If nobody resumes an online save within 30 days, end the match. Eliminated sides lose, remaining sides are undecided, and [results](results.md) and replays open for everyone.

**9.32** In any match, once every human's side is eliminated and two or more AI sides survive, end the match and show [results](results.md) at once. Humans have lost, and surviving AI sides are marked undecided. **Revision 11.39** This and 9.31 do not apply to a match on one device that [started with no human seat](ai.md#maps-and-test-play). An eliminated human whose AI teammate survives is still in contention, so play continues. **[H7](../reviews/round-9-audit.md#findings)** If no surviving human player remains, that eliminated human can resume the saved match.

## Joining

**9.33** Join online through an invitation or a code to a private lobby. No public match list or matchmaking in the first version. Reconsider once there are enough players.

**9.38** Starts follow the map's [seats](maps.md#seats), random unless all human players agree to choose (**10.16**). Random starts are drawn only when the match begins and favor even arrangements (**[J14](../reviews/round-10-audit.md#decisions)**). The host picks the map, [settings](#match-settings), [teams](#teams) and AI seats with their [difficulty and personality](ai.md#personalities) (**11.27**), and can remove players. Any change clears every Ready mark. The host starts once everyone is ready.

**9.34** After the start, a newcomer can replace the AI only in a seat a human left, if all [connected](#votes) surviving human players agree. They inherit the position as [AI takeover](#surrender) does, and the original player can no longer reclaim it. No one who has [spectated](#spectators-and-eliminated-players) or played another seat in that match can take one.

**9.35** A match is either all on one device or one human per device. Mixing shared devices into online play is deferred until after playtesting.

## Agreed pauses

**9.27** An online match pauses on purpose only if every [connected](#votes) surviving human player accepts. Any one of them can resume it after a 10-second countdown if all are connected. Otherwise the 24-hour rule for [saves](#saves) applies (**[H14](../reviews/round-9-audit.md#decisions)**). The turn timer freezes and no commands are accepted. An action already accepted finishes first. **[H5](../reviews/round-9-audit.md#findings)** The pause screen never says whose turn it is. **[H6](../reviews/round-9-audit.md#findings)** Disconnect pauses and the [idle clock](#idle-turns) do not run during it.

## Idle turns

**9.24** Online with the [turn timer](#match-settings) Off, 5 minutes without input opens a vote to end that turn. All other [connected](#votes) surviving human players must agree.

- The first time a player's turn is voted out, they get a 60-second countdown to override it and keep playing. If they do not, the turn ends.
- After that first countdown, used or not, later votes against the same player end the turn at once for the rest of the match.
- Ending works like **End**, committing accepted actions and saving unspent AP for recovery. Any input before the vote passes restarts the 5 minutes.
- Do not name the idle player or their units to opponents on a hidden turn. **[H5](../reviews/round-9-audit.md#findings)** Never show them the override countdown or whether one was given. They return to **Waiting**.

## Spectators and eliminated players

**9.12** Spectators use slots separate from the eight players, and the host turns spectating on or off. They see the whole board without fog, behind a delay so they cannot usefully pass secrets to players. **9.14 provisional** The delay is 12 game ticks, one cycle for a standard unit. Release the remainder when the match ends. Spectators may switch between players' views and the whole board, all behind the same delay. **[H17](../reviews/round-9-audit.md#decisions)** [Balances, orders and transfers](economy.md#privacy) stay hidden from them until the match ends. The [result summary](results.md#summary) still waits for match end.

**9.13** In online play an eliminated player with any surviving teammate, human or AI, keeps watching the team's live [shared view](#teammate-information), without commands or [balances](economy.md#privacy). Otherwise their last known map stays frozen with [elimination notices](victory.md#result-order) only. **[H11](../reviews/round-9-audit.md#decisions)** With [fog off](#match-settings) they keep watching the public board live, without balances, orders or hidden loads. Eliminated players cannot switch to spectating that match. **[H4](../reviews/round-9-audit.md#findings)** Neither can anyone else who has held a seat in it, including a player who left and could still return.

## Votes

Negotiated draws require every surviving player including each teammate. Recheck each proposal at [resolution](victory.md#result-order) using current eligible voters and each unchanged voter's latest choice before input closes. Discard eliminated or replaced controllers' votes. No inheritance. Missing votes and an empty electorate never imply consent. A refusal closes a proposal (**9.28**), so removing a voter who had not approved can leave unanimity (**[H3](../reviews/round-9-audit.md#findings)**).

**[H7](../reviews/round-9-audit.md#findings)** A surviving human player means one who currently controls a surviving position. Someone replaced by AI is not a voter until they take back control.

**[H12](../reviews/round-9-audit.md#decisions)** Votes on [idle turns](#idle-turns), [pauses](#agreed-pauses), [timer changes](#match-settings) and [late joining](#joining) need only the connected surviving human players. A disconnected player's missing vote never blocks them, but no vote passes without at least one voter. Draws and team surrenders still need every required player. An [AI surrender offer](ai.md#votes-and-surrender) (**11.34**) also needs only connected players.

Evaluate all teams on the same post-normal-elimination roster before surrender. Recalculate every AI vote at resolution. Evaluate draws among survivors after surrenders. [AI voting](ai.md#votes-and-surrender) follows **11.32–11.33**.

**9.28** [Draw](victory.md#draws), [team surrender](#surrender) and [timer change](#match-settings) proposals and [AI surrender offers](ai.md#votes-and-surrender) stay open for up to 24 ticks (**provisional**).

- Required players can vote at any time, including outside their turn and during hidden turns. Voting creates no handoff, pause or extra time. On a shared screen each player votes only while in control.
- One refusal ends the proposal. An approval can be withdrawn until the proposal passes. Full agreement takes effect at the next [result check](victory.md#result-order), or the next group for a timer change.
- The same player waits 24 ticks after a proposal closes before making another.
- **[H18](../reviews/round-9-audit.md#decisions) provisional** [Pause](#agreed-pauses) and [late joining](#joining) requests instead stay open for 60 real seconds. One refusal ends them, and the same player waits 60 seconds to ask again. A joining request also lapses if the original player reconnects.

**9.29** Show required voters only that the proposal is open and their own vote, never who refused or has not answered. Team surrender proposals stay within the team. An AI side's [surrender offer](ai.md#votes-and-surrender) goes only to the opposing humans who vote on it (**[L7](../reviews/round-11-audit.md#findings)**). Update a tick-based expiry only at normal [forecast refreshes](visibility.md#forecast), so it reveals no hidden timing. **[H5](../reviews/round-9-audit.md#findings)** Treat the 24-tick wait the same way. Accept a vote on a proposal that has already expired unseen without comment, and show the expiry at the next refresh.

## Surrender

Voluntary individual surrender in duels and free-for-alls. Whole-team surrender requires all surviving teammates. At End or timeout resolve normal victory first. A decided result stands. Otherwise apply accepted surrenders together regardless of submission order using [normal elimination](victory.md#elimination). Check once. One surviving side wins, zero draws even after a decisive HQ capture earlier that group. With multiple survivors consider negotiated draw.

**[H13](../reviews/round-9-audit.md#decisions)** Choosing to leave an online duel or free-for-all counts as individual surrender at the next [result check](victory.md#result-order). Warn before confirming. Leaving during an [agreed pause](#agreed-pauses) is not surrender, so players can stop and resume a [save](#saves). A lost connection or closed game is a [disconnect](#disconnects).

Voluntary team departure without team surrender hands the existing position to AI, preserving assets, units, AP, initiative and fog. **Revision 9.31** Continue only while a human from a surviving side is present in the match, replacing continuation after the last human leaves. See [online saves](#saves). While surviving humans remain on that team, replacement AI agrees to team surrender when all those humans agree. No automatic consent without humans. **11.33** extends this to original AI teammates. **11.34** An AI side that never had a human may [offer surrender](ai.md#votes-and-surrender). See [disconnects](#disconnects) for unplanned absence.

See also [handoffs](visibility.md#playback), [financial privacy](economy.md#privacy) and [post-match access](results.md).
