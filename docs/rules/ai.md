# AI and single-player

[Index](../INDEX.md) · [R5](../rounds/05.md) · [R9](../rounds/09.md) · [R10](../rounds/10.md) · [R11](../rounds/11.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Teams, votes and takeover](multiplayer.md) · [Fog](visibility.md) · [Maps](maps.md) · [AI tests](../playtesting/ai.md) · Built by [AI architecture](../architecture/ai.md), [Hidden information](../architecture/information.md), [Saves, replays and maps](../architecture/storage.md), [Tests](../architecture/delivery.md), [Online play](../architecture/online.md), [Platforms](../architecture/platform.md), [Simulation](../architecture/simulation.md)

All numbers and play standards are provisional. Standards say what good AI play looks like. [Round 13](../rounds/13.md) chooses the [algorithms](../architecture/ai.md#algorithm).

## Fairness

**11.1** An AI is a player like any other. It gets only what a human in the same seat would get, and gives the same legal commands on its own turns.

- Same [fog](visibility.md#observation), last seen map, starting unit [markers](maps.md#knowledge-at-match-start), frozen [forecast](visibility.md#forecast), previews, [contact](movement.md#contact-and-fallback) reveals and [sight shared by its team](multiplayer.md#teams). With [fog off](multiplayer.md#match-settings) it sees what everyone sees, never opponents' balances, orders or hidden loads.
- Hidden results stay hidden. An attack on concealed units tells it nothing a human attacker would not see.
- It never learns the [match seed](scheduling.md#tick-order), the outcome of future ties or another player's plans.
- **[L1](../reviews/round-11-audit.md#decisions)** One exception. An AI never uses [undo](commitment.md#dependencies), so it cannot check many empty routes for free faster than any human could.
- Same AP, [turn timer](commitment.md#deadline), supply, prices and [transfer limits](economy.md#transfers).
- **Test** Change only things an AI cannot know. Its decisions must stay the same.

## Difficulty

**11.2** No level gets advantages. Every level has the same sight, money, income, prices and AP as a human, keeping [equal starting money](multiplayer.md#match-settings) (**9.19**) and [standard payouts](economy.md#provisional-and-deferred).

**11.3–11.4 provisional** Four levels. Lower levels plan less and coordinate less. They never make deliberate mistakes, and each move should still look sensible.

| Level | Planning | Coordination | First attack |
| --- | --- | --- | --- |
| Beginner | The current turn | Units act mostly alone | Late, in small numbers |
| Easy | One turn ahead | Small groups | Later than Normal |
| Normal | A few turns ahead | Combined unit types | When it has a local advantage |
| Hard | Longest plans, including likely replies | Whole army, economy and teammates | As soon as it pays |

Every level still defends its HQ and finishes a win it can see. **[L12](../reviews/round-11-audit.md#findings)** Planning limits how far ahead a level weighs its choices, never whether it carries through work that takes several turns. Even Beginner completes captures, construction and landings, and builds a way [across water](#maps-and-test-play) when the map needs one.

## Personalities

**11.26 provisional** Four personalities for the first playtest. Each shifts priorities, never strength, rules or information. [Difficulty](#difficulty) sets how well it carries them out.

| Personality | Leans toward |
| --- | --- |
| Balanced | No strong lean. Adapts most to the map and enemy |
| Aggressive | Early units, scouting and raids. Accepts even trades |
| Defensive | Overwatch, repairs and holding ground. Attacks with a clear advantage |
| Economic | Oil Wells, Refineries and Cities first, then stronger units |

A lean never overrides [defending its HQ](#strategy) or taking a clear win. **Deferred** specialists such as Air, Naval and Armor until after the first playtest.

**11.27** The host sets difficulty and personality for each AI seat in the [lobby](multiplayer.md#joining). New AI seats start as Normal and Random.

- Everyone sees each AI's difficulty and chosen personality. Changes clear Ready marks like any other setting (**9.38**).
- Random draws one of the four when the match begins, from the [AI seed](#seeds-and-replays). It stays **Random** to everyone, including teammates, until the [results](results.md#summary).

## Seeds and replays

**11.5** Each AI has its own hidden seed, set for every seat at match start in case AI [takes over](#takeover) later (**[L6](../reviews/round-11-audit.md#findings)**), and drawn separately from the [match seed](scheduling.md#tick-order) and [map seed](maps.md#random-maps). None reveals another.

- The seed only varies choices between plans of similar value, so matches differ.
- The same seed, settings and observations always give the same decisions. Computer speed, frame rate and real time never change them.
- **[L6](../reviews/round-11-audit.md#findings)** Observations include the recorded order of commands and [signals](#teamwork), never the clock. An AI takes in new signals only at the start of its group or between its actions.
- **[L6](../reviews/round-11-audit.md#findings)** The [turn timer](commitment.md#deadline) still applies, including the time left after a mid-group [takeover](multiplayer.md#disconnects). It counts thinking, not the [playback](#pace) of the AI's moves. If it runs out, the group ends as for a human and that moment is recorded. This can cut a turn short but never changes a choice.
- [Saves](multiplayer.md#saves) keep each AI's seed, memory and plans, so reloading never gives a different move.
- [Replays](results.md#summary) play back recorded commands and never ask the AI again, so later AI updates cannot change them.

## Pace

**11.6** Visible AI turns play at Normal, Fast or Instant speed, with a skip button. Alone against AI, change it at any time. Online and on a shared device the host sets one speed in the lobby. Speed also scales pauses during AI turns, replacing the fixed [sighting](movement.md#sightings), [contact](movement.md#contact-and-fallback) and [overwatch](overwatch.md#reaction) lengths there. It never changes rules, results or a human's [turn timer](commitment.md#deadline), and a summary of visible events stays available after a skip. [Teammates](multiplayer.md#teammate-information) watch an AI teammate's turn live at the same speed.

- **[L5](../reviews/round-11-audit.md#findings)** Pauses keep their normal length on a human's turn, even when an AI unit is seen or fires overwatch. That human can [continue early](presentation.md#motion) (**12.33**).
- **[L5](../reviews/round-11-audit.md#findings)** An AI's own sighting and contact pauses show only to its teammates. Opponents would otherwise learn that it had seen something.
- **[L5](../reviews/round-11-audit.md#findings)** Every online lobby shows the speed setting, even without AI seats, since AI can take over later. Default Normal (**provisional**).
- **[L5](../reviews/round-11-audit.md#findings)** Online, a skip only jumps your own view ahead. The match keeps the host's speed for everyone else.

**11.7 provisional** In every match with AI and hidden information, show the neutral **Waiting** state for the same 1 second after every [group](scheduling.md#groups), whether or not a hidden AI acted. All hidden AI turns in that gap, including automatic skips, finish inside it. This also applies to playing alone. It never says that an AI is thinking. [Handoff](visibility.md#playback) and [teammate](multiplayer.md#teammate-information) rules still decide whether the board stays visible. An AI that overruns gives the same timing hint already [allowed](visibility.md#forecast) for humans, so the [work budget](../architecture/ai.md#work-budget) must make overruns rare.

- **[L3](../reviews/round-11-audit.md#findings)** When an [AI takeover](multiplayer.md#disconnects) brings the first AI into a match, the wait starts for everyone only once every surviving opponent has had the normal [forecast refresh](visibility.md#forecast) that shows the takeover. When the last AI hands back control, the wait stops the same way. Neither change gives the news early.
- **[L4](../reviews/round-11-audit.md#findings)** An AI turn that another human can see plays for them at the set speed, so **Waiting** lasts longer for the rest, as it does during a human's hidden turn. Speed and skip never shorten the 1 second.

## Memory and scouting

**11.8** An AI plays from its [last seen map and markers](visibility.md#observation). It may also remember when and where it saw something, as an attentive human would. It treats old information as uncertain, never as current fact.

**11.9 provisional** Guesses get better with [difficulty](#difficulty). They use only what the AI has seen and rules everyone knows, never the real hidden position. **[L11](../reviews/round-11-audit.md#findings)** These limits apply wherever the [tactics](#tactics) and [strategy](#strategy) below speak of likely or expected enemies.

| Level | Guesses about unseen enemies |
| --- | --- |
| Beginner, Easy | None beyond remembered sightings |
| Normal | Where units it has seen could have moved since |
| Hard | Also what the enemy could have built, from known buildings, prices and elapsed ticks |

**11.10** It scouts when missing or old information matters to its next decision, such as an attack route, an expected raid or the defenses around an enemy HQ, whose place is [known from the start](maps.md#knowledge-at-match-start). It prefers fast, cheap or long-sighted units and accounts for [forest and submarine concealment](lines.md#detection). It uses [Radar](lines.md#radar) and [sonar](naval.md#detection) only with a reason to expect contacts.

## Tactics

- **11.11 Movement and terrain** Plan for the whole [group](scheduling.md#groups), so units do not block each other. Weigh cover, height, visible [overwatch](overwatch.md) and the delay that spent AP adds. Keep fragile and indirect units behind others. Withdraw damaged units to repair when that is worth more than fighting on.
- **11.12 Targeting** Prefer kills, threats to its HQ, capturers and favorable [damage types](combat.md#damage-types). Avoid [blasts](combat.md#blasts) on friendly units unless the trade is clearly good. Fire at empty ground only on a visible tile where an enemy is likely, never at a marker alone.
- **11.13 Overwatch** Arm [eligible units](overwatch.md#stance) when an enemy is likely to cross their range and attacking or saving AP is worth less. Draw out known stances with tough units before moving valuable ones.
- **11.14 Capture** Start a [capture](buildings.md#capture) when the unit can probably survive to its next activation, and protect it until then. Accept more risk for an enemy HQ.
- **11.15 Transports** Load only with a planned landing, escort loaded craft and unload near the objective. Never leave passengers aboard without a purpose.
- **11.16 Aircraft** Avoid known air defense, return damaged aircraft to [repair](health.md#repairs) and keep [landing slots](aircraft.md#landing) free. Do not leave aircraft parked within enemy reach.
- **11.17 Ships and submarines** Counter enemy submarines with [sonar](naval.md#detection) from Destroyers or its own submarines, and keep one near valuable ships when submarines are likely. Dive only when hiding is worth the AP. Use bombardment and missiles against land targets spotted by others.

## Strategy

- **11.18 Openings** Choose from the actual position, money and map, never a fixed list. Typical priorities for each [suggested start](maps.md#starts):

| Start | First priorities |
| --- | --- |
| Standard | Claim the near Oil Well, train foot units, scout, then add armor or income |
| HQ only | Barracks first, or what the map needs to cross water. The Engineer builds it close to the HQ, away from known threats, waiting for income if money is short |
| Coastal | As Standard, with early sea scouting and a landing where it beats a land route |
| Developed | Use every producer early and contest the middle sites |

- **11.19 HQ Engineers and construction** Train Engineers at the [HQ](buildings.md#facilities) when no Barracks can or another one is clearly useful, since ordering delays income. Build only where the Engineer can probably finish, and never seal its own [exits](deployment.md#exits).
- **11.20 Oil Wells and income** Hold [Oil Wells](economy.md#claims) with cheap units and weigh each payment against a unit tied down. Build a Refinery only with time to repay its price.
- **11.21 Upgrades and army mix** Answer enemy units it has seen or can reasonably expect. Upgrade when it expects to order several advanced units there.
- **11.22 Supply** Plan a City before [supply](supply.md) blocks useful orders. Near the ceiling, favor stronger units over more units.
- **11.23 HQ defense** Track which enemies it knows of could reach its HQ, plus any its [level](#memory-and-scouting) can guess. Keep a defender or a timely response, and treat a [capture warning](buildings.md#capture) as an emergency.
- **11.24 Recovery** Keep a way back from [zero units](victory.md#recovery) while weak, including an open exit and enough money or income. At zero units order the fastest useful unit that can deploy, [canceling](production.md#cancellation) other orders if needed.
- **11.25 Free-for-all** Attack the best opportunity or the biggest threat, judged by distance, weakness and danger from what it knows. Treat humans and AI players the same. No agreements between separate sides (**9.1**).

## Teamwork

**11.28 provisional** Teammates, human or AI, can send four signals: **Attack here**, **Defend here**, **Pick me up** and **Need money**.

- Only surviving teammates see them. Opponents, eliminated players and spectators do not until the match ends. Send one at any time, like a [vote](multiplayer.md#votes), or on a shared device while in control. A signal is not a command. It gives no pause, extra time, sight or information about hidden turns.
- An AI answers Yes or No at once from what it knows then, and acts on its own turns. It follows a request unless that would badly hurt its position, and drops it when it no longer makes sense. AI teammates can send signals too.
- One open signal of each kind per player. A new one replaces the old.
- Saves and replays record signals in order with commands, since they change AI [decisions](#seeds-and-replays).

**11.29** On **Need money** an AI gives what it can spare after its own urgent needs, under the normal [transfer limits](economy.md#transfers). Unasked, it sends money only when a teammate could otherwise be [eliminated](victory.md#recovery), early enough for them to use it. It never empties its own balance if that risks its own recovery.

**11.30** When you board an AI teammate's craft you can mark a destination, visible only to the team. **[L9](../reviews/round-11-audit.md#findings)** Set or change the mark at any time while aboard, like a signal. The AI heads there and unloads as close as is safe. Without a mark, or if the place becomes unreachable, it unloads at the next safe place.

- An AI repairs teammates' units and buildings when that helps the team more than its other uses of the turn.
- AI units do not board a human teammate's craft, since only that human could unload them (**provisional**). **[L10](../reviews/round-11-audit.md#findings)** So an AI sends **Pick me up** only to AI teammates. Aircraft may still land on a human teammate's [Carrier](aircraft.md#carrier), since they take off on their own turns.

**11.31** An AI does not stop in a teammate's only open [exit](deployment.md#exits), landing slot or building unless it is guarding against a visible threat there. It leaves on its next activation once the threat is gone. **[L14](../reviews/round-11-audit.md#findings)** It may also use a teammate's [Airfield](multiplayer.md#allied-access) or stop at their building for [repairs](health.md#repairs), and leaves once repaired or when the teammate needs the slot.

## Votes and surrender

AI players follow the normal [proposal](multiplayer.md#votes) lifetime, privacy and result checks. Their votes are recalculated at resolution. **[L6](../reviews/round-11-audit.md#findings)** An AI answers a draw or team surrender only at the first [result check](victory.md#result-order) after every required human has approved, never earlier. A refusal at a hidden check shows at the next [forecast refresh](visibility.md#forecast). These rules cover original and replacement AI unless stated.

- **11.32 Draws** An AI with surviving human teammates agrees when all of them do. An AI on a side without them agrees unless it believes its side is winning, judged only from what it knows. Its answer can hint at that judgment. An AI never proposes a draw. **[L2](../reviews/round-11-audit.md#decisions)** This includes a replacement alone on its side. A draw it accepts is no worse than the result it expects, while a surrender would always be a loss.
- **11.33 Team surrender** Every AI teammate agrees when all surviving humans on the team agree. This extends the confirmed replacement rule to original AI teammates. There is still no consent without humans.
- **11.34 Surrender offers** An AI side that never had a human offers surrender when it judges its position hopeless. **[L8](../reviews/round-11-audit.md#findings) provisional** Hopeless means all of these, judged for the whole side from what it knows:
    - It has too few units left to stop the enemy it knows of.
    - It cannot rebuild enough before it expects to lose its last HQ.
    - It has no win in reach, such as a capture of an enemy HQ under way.
  - Offer only when two sides remain and the other has a surviving human. Otherwise the AI plays on.
  - The other side's [connected](multiplayer.md#votes) surviving humans must all accept. One refusal closes the offer, and the usual 24-tick wait applies before another.
  - **[L7](../reviews/round-11-audit.md#findings)** Only those humans see the offer. Each sees that it is open and their own vote, never who refused or has not answered. Their AI teammates have no vote. The offer stays open up to 24 ticks, and an approval can be withdrawn until it passes (**9.28–9.29**).
  - **[L7](../reviews/round-11-audit.md#findings)** An AI team makes one offer for the whole side, and the 24-tick wait covers the side, so its members cannot take turns asking. The offer lapses if the side is no longer hopeless when it would take effect.
  - An accepted offer counts as an [accepted surrender](victory.md#result-order) of the whole AI side at the next result check. Refusing changes nothing.
  - Show an offer only at a normal [forecast refresh](visibility.md#forecast), so it reveals no hidden timing. It does reveal that the AI is nearly finished.
  - A replacement AI never offers, since the player may return.

## Takeover

[Existing rules](multiplayer.md#disconnects) decide when AI takes over, what it keeps and how the player returns.

- **11.35 provisional** A replacement is always Normal and Balanced, whatever the other AI seats use.
- **11.36** It finishes what was started unless that is clearly bad, such as captures, [Engineer jobs](buildings.md#construction), loaded landings and pending actions in a half-played group. Then it plays normally to win.
- It keeps paid [orders](production.md#interruption) and never [demolishes](buildings.md#damage-and-removal) or cancels an order except in an emergency, such as a needed [recovery](victory.md#recovery), since the player may return.
- It starts from what that seat has seen, including remembered sightings. It never learns the player's private plans beyond visible orders, jobs and marked [destinations](#teamwork).
- **[L1](../reviews/round-11-audit.md#decisions)** It never undoes the player's pending moves either.
- **[L9](../reviews/round-11-audit.md#findings)** Teammates' passengers stay aboard, and their owners can now mark a [destination](#teamwork). Signals the replaced player had sent close, like their [votes](multiplayer.md#votes). Teammates' open signals stay, and the AI answers them.
- **[L9](../reviews/round-11-audit.md#findings)** When the player returns, or a [newcomer](multiplayer.md#joining) takes the seat, the AI's own signals close and its answers lapse. Destination marks and teammates' signals stay visible but bind nobody. AI passengers already aboard wait for the human to unload them.

## Maps and test play

- **11.37** An AI must be able to play every [valid map](maps.md#validation), including random, **Uneven** and custom ones. It reads the map as given and needs no hints from the map maker. Where no land route exists, it builds what it needs to cross by sea or air, as [10.13](maps.md#validation) guarantees is possible.
- **11.38** The same rules hold with eight players. Difficulty never drops because a match has more players or units.
- **11.39** Each AI seat in [test play](maps.md#editor) has its own difficulty and personality, as in the [lobby](#personalities). [Test play](maps.md#editor) still leaves no save, result or replay.
- **11.39 Watching AI only** Test play and skirmish on one device can start with AI in every seat. Online lobbies still need a human.
  - This is an exception to ending or freezing [matches without humans](multiplayer.md#saves) (**9.31–9.32**), only for matches that started with no human seat. Play until a normal [result](victory.md#result-order).
  - The watcher sees the whole board or any player's view, including balances and orders, with no [spectator delay](multiplayer.md#spectators-and-eliminated-players) or fixed [wait](#pace). There is no human player to protect secrets from. The watcher cannot give commands or take a seat.
  - Pause, change [speed](#pace) or stop at any time. In skirmish, leaving keeps the [save](multiplayer.md#saves), and results and replays work as usual.
  - Warn when no [tick limit](multiplayer.md#match-settings) is set, since AI sides never propose draws or offer surrender to each other. [Permanent stalemate](victory.md#draws) still ends the match.
  - **[L15](../reviews/round-11-audit.md#findings)** A **Random** personality stays hidden from the watcher too until the [results](results.md#summary). Resuming a save needs no [Ready screen](visibility.md#playback), and the 30-day limit covers online saves only.

## Single-player

- **11.40** Skirmish is a normal match on one device with one human and AI in the other seats, or [AI in every seat](#maps-and-test-play) (**11.39**), with any map, teams and [match settings](multiplayer.md#match-settings). It uses the same [lobby](multiplayer.md#joining) screen, [saves](multiplayer.md#saves), [results](results.md#summary) and replays. Included in the first playtest.
- **11.42 provisional** The first playtest includes a few short guided lessons from the main menu, on small fixed maps with built-in steps.

| Lesson | Teaches |
| --- | --- |
| Turns | [Movement](movement.md) and [terrain](terrain.md), [AP](activation.md), [tick order](scheduling.md#tick-order), groups, saving AP and undo |
| Combat | [Cover](terrain.md#ground), [sight and fire lines](lines.md), [damage types](combat.md#damage-types), [overwatch](overwatch.md) and [fog](visibility.md) |
| Winning | [Oil Wells](economy.md#claims), [orders](production.md#orders), construction and [HQ capture](buildings.md#capture) |

Players can skip or repeat any lesson. Lessons use normal rules against a Beginner AI, need no script system or [special objectives](maps.md#deferred), and leave no results or replays. **[L16](../reviews/round-11-audit.md#findings)** They leave no save either, so a lesson closed early starts over.

### After the first playtest

- **11.41** (settles **10.31**) Scenarios are maps with a preset position, settings and simple triggers from a fixed list in the editor, such as adding units at a tick or showing a message on capture. No programming, so shared scenarios stay safe. Set the list then. Custom goals wait for [special objectives](maps.md#deferred) (**10.30**, **11.45**), which stay deferred.
- **11.43** Challenges come first, each one map with a preset position and goal. Goals that need only normal victory, such as winning before a tick, do not wait for 10.30.
- **11.44** A campaign of linked missions follows, built with the same scenario tools.
