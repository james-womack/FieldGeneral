# Match interface

[Index](../INDEX.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Motion, access and sound](presentation.md) · [Screens and notices](screens.md) · [Fog](visibility.md) · [Interface tests](../playtesting/initiative.md#presentation-tradeoffs) · Built by [Hidden information](../architecture/information.md), [Client](../architecture/client.md), [Platforms](../architecture/platform.md), [Tests](../architecture/delivery.md), [Simulation](../architecture/simulation.md)

All numbers are provisional. Items marked **Default** were proposed without asking and approved for playtesting in the [Round 12 audit](../reviews/round-12-audit.md#decisions).

## Cues and hidden information

**12.1** Every cue comes only from what its viewer may know under [fog](visibility.md#observation), the [frozen forecast](visibility.md#forecast) and [event-time playback](visibility.md#playback). This covers sounds, music, camera, minimap, alerts, animation, highlights, buttons, tooltips, error messages and the log.

- **Test** Change only something the viewer cannot know. Everything they see and hear stays the same, apart from the timing hints the rules already allow.
- A button, warning or reason uses the acting player's own information. If a hidden fact blocks an action, the button still works and the action resolves under its own rule, such as [contact](movement.md#contact-and-fallback).
- Never show that something was left out. No blank log lines, gaps, counts of hidden events or messages such as "hidden unit".
- An opponent's sighting, contact and thinking pauses never appear in what others watch, whether a human or [AI](ai.md#pace) is moving. They would show that the mover had found something.
- With [fog off](multiplayer.md#match-settings) the same rule still protects balances, orders and hidden loads.

**12.2** Sound off, reduced motion or skipped playback never costs a player information. Every sound with a meaning also has a visible cue, and every moving cue has a still form. None of these settings gives extra information either.

## Inputs

**12.3** The first playtest fully supports gamepad as well as mouse and keyboard. Every action works on a gamepad alone, and on mouse and keyboard. Nothing depends on hover, precise pointing or a chord that only one device has.

- Changing device mid-match is allowed at any time. Button prompts follow the device last used, with the names and signs of an Xbox or a PlayStation controller.
- One key, or holding the menu button, shows the controls at any time except in a network lobby. The page fits what the player is doing, begins with a short walkthrough and names the keys of the device in use. It opens like the pause menu, so a [shared device](visibility.md#playback) covers the board.
- The gamepad moves a tile cursor that snaps to tiles, units and timeline entries. Whatever a mouse shows on hover, the cursor shows on focus.
- On a [shared device](visibility.md#playback) players may share one controller or use one each. Only the player in control can give input.

## Camera

**12.4** Mild perspective, replacing the orthographic idea in the README. Keep the angle narrow and steep enough that far tiles stay easy to select. Since far tiles look smaller, ranges and distances are always drawn on the tiles and never left to the eye.

**12.5** Rotate in quarter turns between four diagonal views, one button each way. A small compass shows map north, which stays fixed for [route](movement.md#routing) and [exit](deployment.md#exits) tie breaks. Rotation changes only the view.

- A unit behind high ground or a tall building shows as an outline if the viewer can currently see it under [fog](visibility.md#observation). A remembered [marker](visibility.md#observation) keeps its marker style there. A tile the viewer cannot see never gets an outline.

**12.6 Default** Zoom from about 8 tiles across to the whole map, toward the pointer or cursor. Far out, units become flat icons with their color, emblem and type. Pan with the right stick, keys, drag or screen edge, stopping just past the map edge. Edge panning can be turned off.

**12.7** The camera follows events the viewer can see while watching: other players' turns, [handoff playback](visibility.md#playback) and live [teammate turns](multiplayer.md#teammate-information). Moving the camera yourself stops tracking until the next watched turn. Tracking can be turned off, which shows an edge arrow and a jump button instead.

- On your own turn it moves by itself only for a new [sighting](movement.md#sightings), a contact or an [overwatch](overwatch.md#reaction) shot that is off screen.
- When a unit leaves sight, the camera stops at the last tile where it was seen. It never drifts on, waits for it or points toward where it went.
- For [indirect fire](combat.md#targeting) from a hidden shooter it goes only to the impact. No trail, arrow or camera angle hints at the source.
- It never moves during a hidden turn, and never moves to a hidden result.

## Players and teams

**12.8** Each player has one of eight [unique colors](multiplayer.md#teams) and one of eight simple emblems, such as a star or diamond. Both appear on unit bases, buildings, the timeline, the minimap, [markers](visibility.md#observation) and player lists. Color never carries meaning alone.

- **[M4](../reviews/round-12-audit.md#decisions)** Blue, red, green, purple, orange, yellow, pink and black. Every team patch and emblem gets a thin light edge, so green stands out from olive paint and black from dark recesses. The [model guide](../../asset-src/MODEL_GUIDE.md#paint-and-materials) has all eight shades. The last four are **provisional** until seen on every model. Players pick a free color in the lobby, and each color always has the same emblem. Check every color against the green and grey unit paint, all terrain and the yellow [skip](scheduling.md#groups) highlight.
- A setting swaps all units and buildings to friend-or-foe colors on your own screen only: one for you, one for teammates and one for enemies. Off by default. Emblems and borders stay, so everyone can still be named.

**12.9** In [team play](multiplayer.md#teams) (**9.11**) a border around the emblem marks the team, with one style per team, such as solid, double or notched. A team of one needs no border, so four styles cover every split of eight players.

## Timeline

Follows the [forecast rules](visibility.md#forecast). Each visible unit or building appears once, at its next activation.

**12.10** A strip along the top reads from next to later. Each [group](scheduling.md#groups) is one stack with its player's color and emblem and the number of members the viewer can see. The group now playing is open. Any stack opens to show its members, each with its name and a portrait that a setting hides.

- Show no tick numbers, gaps, bars or time scale on the strip. Hover or focus on a member shows exactly two numbers, **Remaining ticks** and **Speed**.
- Never split, space or mark a stack because of a hidden actor. A count covers visible members only and never says that others may exist.
- Frozen units and buildings, such as [passengers](transport.md#timing) and [occupied buildings](buildings.md#occupation), leave the strip until released. Owners see the frozen ticks on the [unit card](#inspection). Opponents never see that a passenger exists.
- [Orders](production.md#orders) are not timeline entries. Their progress shows to the owner at the producer.

**12.11 Default** Drag, wheel or stick scrolls the strip, and one button returns to the front. It never scrolls by itself while someone is browsing it. Hover or focus highlights the actor on the map, selecting moves the camera to it, and selecting an actor on the map highlights its stack. A filter can show only your own, your team's or one player's entries. A filtered strip is labeled and keeps the true order.

**12.12** Entries move only when the forecast [refreshes](visibility.md#forecast) or when something the viewer sees changes them, such as a kill, a new sighting or lost sight. Such a change touches only its own entry, and every other countdown stays frozen until the refresh (**[M8](../reviews/round-12-audit.md#findings)**). All changes from one refresh play together in one short slide, so nobody can count separate hidden changes. Lost sight removes an entry with the same plain fade whatever happened to the unit.

## Orders

**12.13** Point at a target to preview, press to carry out. With one of your eligible units selected, pointing at a tile previews a [move](movement.md#routing) and pointing at a legal enemy previews an [attack](combat.md#targeting). Everything else has a button, such as overwatch, capture, claim, landing, boarding, unloading, repair, scans, waypoints and [firing at empty ground](combat.md#targeting).

- Pointing at a tile with several legal targets, such as a unit, its building and an aircraft overhead, picks one and offers a key to cycle through them. Weapons cycle the same way. The first choice deals the most damage, judged only from what the player sees.
- A tile that looks empty always previews as a move, whatever is really there. Pointing never reveals a hidden occupant.
- Buildings open their orders, upgrade, repair or scan buttons when selected.

**12.14** Actions that can never be undone take a second press. The first press holds the preview on that target, the second carries it out and any other target cancels it. This covers attacks, orders, cancellations, upgrades, transfers, scans, boarding, unloading and repairs of units. A setting allows one press.

- Moves keep their [single press](activation.md#actions). Pending overwatch, captures, claims, Engineer jobs, diving, surfacing and an Engineer's repair of a building (**[M14](../reviews/round-12-audit.md#findings)**) also take one, since [undo](commitment.md#dependencies) still works until End or timeout.
- The hold is a preview. It reserves nothing, and [timeout](commitment.md#deadline) discards it.
- Friendly units in a [blast](combat.md#blasts) and zero damage are named in the held preview, only for units the player can see.

**12.16 Default** At the start of a group, select its first member in timeline order that can still act, without moving the camera if it is on screen. Next and previous buttons step through members that can still act. A finished unit stays selected until the player moves on, so its undo stays in reach. **[M6](../reviews/round-12-audit.md#decisions)** The **End** button shows how many members with an apparent action have not acted, and one press always ends the group without a question. The count uses the [opening check](scheduling.md#groups) and owner information only, so a hidden blocker never changes it. Resting members never count, nor do members that could only cancel an order (**[M15](../reviews/round-12-audit.md#findings)**).

**12.17** One button or shortcut sets the selected actor to [Rest](scheduling.md#rest) or wakes it. Resting actors show a small icon to their owner and teammates only. A list of everything resting is one press away, with **Wake all**. The start-of-group display says which members woke and why, in terms the owner already knows.

**12.18 Default** Every action has a keyboard shortcut and a gamepad button or wheel entry, shown on its button. All can be remapped, with left-handed layouts. Shortcuts cover next and previous member, attack, overwatch, wait, Rest, undo, End, overlays, rotate, zoom, timeline, log, map notes and the Unit Directory.

**12.19** Cancel steps back one level, first the held preview, then the route, then the selection. It never undoes an accepted action. Undo is a separate button.

- Undo reverses the latest action that can still be undone. Holding it lists all of them, since [independent actions](commitment.md#dependencies) can be undone in any order.
- A locked action says why using known facts only, such as "you sighted an enemy", "attacks cannot be undone" or "another unit depends on this". A hidden hit or loss never changes the list or the reason.
- No redo. Give the order again.

## Inspection

**12.15 Default** Hover or focus shows a short tooltip, and select or a hold opens the unit card. Any visible unit or building can be inspected at any time, including while waiting. The card has a portrait, a health bar with its percentage and a table of the other values. Below them it names the land under the unit and what that does for it: [cover](terrain.md#ground) from direct and indirect fire, the cost to enter and whether it hides the unit. Aircraft and vessels have no such line.

| Card | Shows |
| --- | --- |
| Your own | Health, AP, movement left, Remaining ticks, Speed, weapons, sight, cargo, orders and pending actions |
| A teammate's | As your own, without [orders and purchases](multiplayer.md#teammate-information) |
| An enemy's, in sight | Health, type, Remaining ticks, Speed, weapons, committed [overwatch](overwatch.md#stance), [claims](economy.md#privacy) and the generic [work indicator](buildings.md#construction) |
| A marker or remembered building | What was last seen there, labeled **Last seen**. No ticks or current health |

Never show an enemy's cargo, even as empty or unknown for that one craft. Every transport and Carrier shows the same capacity line. AP and saved AP stay private to the owner's side.

## Previews and overlays

All previews use the acting player's own information and [last seen map](visibility.md#observation).

**12.20** The movement preview draws the [route](movement.md#routing) tile by tile with waypoints, exposed tiles and the stopping place. It shows the [AP cost, total movement AP and AP left](activation.md#actions), movement points left, the resulting delay in ticks and the land and cover at the stopping place. Reachable tiles are shaded, with a second shade for tiles needing another move. The **Avoid overwatch** toggle sits beside the route.

**12.21** The attack preview shows the target's health before and after as a [percentage](health.md#survival), the damage and whether it destroys the target, the AP cost and that the attack ends the activation. Expand it for each step in order: base damage, [damage type](combat.md#damage-types), barriers and corners, then [cover](terrain.md#ground). Health after damage follows the 1–99% display limit for survivors.

- An area preview outlines every blast tile and lists only targets the player can see. An empty tile shows damage by type, never "no target". See [hidden results](combat.md#blasts).
- When a target is out of reach, say which known limit stops it, such as range, sight, an obstacle, immunity or AP.
- Each move preview can also show which visible enemies would be in range from the stopping place.

**12.22 Default** Tiles out of sight are dimmed but keep their last seen terrain, buildings and [markers](visibility.md#observation). Markers look flat and grey with their owner's emblem and a **Last seen** label. A preview that crosses dimmed tiles is marked as based on old information. The mark depends only on what is in sight now, never on whether anything really changed.

**12.23 Default** Overlays toggle on for the selected actor or a chosen tile, and more than one can stay on.

| Overlay | Shows |
| --- | --- |
| Sight | Tiles the actor sees now, or would see from a previewed stop, judged with known terrain |
| Range | Tiles within weapon range, with blocked lines marked and [minimum range](combat.md#targeting) cut out |
| Elevation | Height numbers and stronger shading, plus edges too steep for the selected unit |
| Movement | Cost to enter each tile for the selected unit |

Height always shows through edge lines and shading, even with overlays off, since slopes decide [movement and sight](terrain.md#elevation).

**12.24** One toggle shades every tile that enemies in sight could attack on their next activation, including after moving. Darker shading means more attackers, and focus on a tile lists them. A [move preview](#previews-and-overlays) also counts the attackers that could reach its stopping place.

- Use only enemies the player's side sees now, with full AP and known terrain. Markers, remembered buildings and hidden enemies add nothing. The label always reads **Visible enemies only**, whether or not others exist.
- Judge each enemy alone by its [movement and weapons](roster.md#movement-and-tempo). Ignore other units blocking it and whether anyone could spot the target, since a hidden spotter might. Shading may be wider than the truth but never misses what a visible enemy could do by itself over known terrain on its next activation.
- **[M13](../reviews/round-12-audit.md#findings)** Include every weapon, [takeoff](aircraft.md#flight) for parked aircraft, [diving, surfacing and both missile states](naval.md#navigation) for submarines, and the [costly step](movement.md#steps). Units with 1 AP cannot move and attack, so shade only from where they stand. A move preview counts only weapons that could legally hit that unit.
- **[M13](../reviews/round-12-audit.md#findings)** A visible transport adds only its own weapons. Passengers never add anything, and the overlay never hints that some may be aboard.
- Show areas where a [blast](combat.md#blasts) could reach, and committed [overwatch](overwatch.md#stance) coverage in its own style.
- Selecting one enemy shows that enemy alone.
- An unseen change, such as a cleared forest, can make the shading wrong. It follows the [last seen map](visibility.md#observation) like every preview.

## Match screen

**12.25 Default** Keep the center of the screen clear.

| Place | Shows |
| --- | --- |
| Top | [Timeline](#timeline), turn timer and, with a [tick limit](multiplayer.md#match-settings), ticks left |
| Top right | Money and supply used, reserved and total, with the player list behind one button |
| Bottom left | [Minimap](#match-screen) and overlay toggles |
| Bottom center | Unit card and action buttons |
| Bottom right | Undo, next member and **End** |
| Right edge | Alerts and [open votes](multiplayer.md#votes), with the log behind one button |

Panels can be hidden, and one button hides everything but the timer.

**12.26** A health bar floats over every unit in sight, with the [percentage](health.md#survival) beside it once damaged. A unit out of sight hides its health, also what it was when last seen. Damaged buildings show the same bar and number, undamaged ones nothing by default. A button held or a setting shows every number. Remembered buildings show their last seen health in the marker style.

**12.27** The player list shows each player's color, emblem, team and state, which is playing, eliminated, disconnected or **Replaced by AI**, plus each AI's difficulty and personality. Show changes only [when they may be known](multiplayer.md#disconnects).

- Money, orders and purchases follow [financial privacy](economy.md#privacy). Your own always show. Teammates' balances show only during your own input. Opponents get no line at all, not even a hidden amount. Money and supply on screen change only together with their [alert](#match-screen), so a gift received while waiting does not show early (**[M8](../reviews/round-12-audit.md#findings)**).
- Objectives list each surviving enemy HQ with a button to view it, your own HQ and its state, and any tick limit. An HQ's state is as last seen. **Capture warnings** also appear here.
- Never count enemy units, buildings, supply or income, even only visible ones.

**12.28** The minimap shows the same [remembered map](visibility.md#observation) as the board, with current sight, player emblems, markers and the camera frame. Selecting a place moves the camera. It marks only events the viewer sees, and it can turn with the camera or stay north up. An unseen change never makes it flicker or redraw.

**12.29** Alerts name what happened and jump to the place when chosen. They never cover the board or stop play.

| Alert | When |
| --- | --- |
| [Capture started](buildings.md#capture) on your building, naming only the building | At once, even while waiting. The small hint that a hidden group ended is accepted (**[M3](../reviews/round-12-audit.md#decisions)**). On a shared device after **Ready** |
| Attack on your units or buildings, or a loss | As the viewer sees it. On a shared device after **Ready**. No source for a hidden shooter |
| New [sighting](movement.md#sightings) or contact | On your own move |
| Order finished, blocked or deployed | With the next [forecast refresh](visibility.md#forecast), so it never shows that hidden ticks have passed. The unit itself appears with the alert, or [just before an event](visibility.md#forecast) that needs it. A blocked order never names a hidden cause |
| Money received from a teammate | On your [next control](economy.md#privacy), never while waiting |
| Votes, disconnects and eliminations | Under their [own rules](screens.md#votes-and-notices) |

**12.30** The log lists events the viewer saw, in the order seen, grouped by turn, and each entry jumps to its place. **Since your last turn** gathers the newest ones and is the [summary](ai.md#pace) after a skip.

- Entries name actors only as far as they were seen. "Your Tank was hit" stands alone if the shooter was hidden.
- No tick numbers or real times during play, no numbering gaps, and nothing for undone moves or hidden results. A private [skip](scheduling.md#groups) appears only in the owner's log.
- On a shared device each player has their own log.

**12.31** The [Unit Directory](health.md#survival) opens from the main menu, the match and every unit card. It lists every unit and building with true health, AP, movement, speed, sight, weapons, price, supply, build time, producer and tier, plus the damage and terrain tables. It shows rules only and never anything about the current match, and it can compare two units.
