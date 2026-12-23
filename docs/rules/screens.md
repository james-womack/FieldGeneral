# Screens and notices

[Index](../INDEX.md) · [R12](../rounds/12.md) · [R13](../rounds/13.md) · [Match interface](interface.md) · [Motion, accessibility and sound](presentation.md) · [Teams, votes and saves](multiplayer.md) · [AI](ai.md) · [Maps and editor](maps.md) · [Results](results.md) · Built by [Client](../architecture/client.md), [Online play](../architecture/online.md), [Saves, replays and maps](../architecture/storage.md), [Hidden information](../architecture/information.md), [Simulation](../architecture/simulation.md)

All numbers are provisional. Items marked **Default** were proposed without asking and approved for playtesting in the [Round 12 audit](../reviews/round-12-audit.md#decisions). [Cue rules](interface.md#cues-and-hidden-information) **12.1–12.2** apply throughout.

## Waiting and handoff

**12.36** During **Waiting** the board stays visible with a small steady banner. Players can inspect, use overlays and try out move and attack previews for their own units, but give no orders. This covers online play, one human against AI and [AI turns](ai.md#pace) between teammates on one device.

- The banner always looks the same. It names nobody, has no timer or progress bar, and never restarts between hidden turns.
- **[M17](../reviews/round-12-audit.md#findings)** When teammates share a device, nobody is in control during an AI turn. Hide balances, orders, purchases and private notes until the next **Ready**, as in the [quick handoff](visibility.md#playback). Inspection, overlays and move and attack previews stay available.
- Previews use the [frozen forecast](visibility.md#forecast) and last seen map. Nothing tried out is kept as an order, and it closes when the next visible turn or your own turn begins.
- **[M6](../reviews/round-12-audit.md#decisions)** Players can place map notes at any time, on a shared device only while in control, and choose private or team for each. They change nothing in the match and are separate from last seen [markers](visibility.md#observation).
    - A private note can hold a short text. Nobody else sees it.
    - A team note uses one of a few fixed icons (**provisional**) and no text. Surviving teammates see it in its owner's color and emblem, never opponents or spectators. AI ignores it, since only [signals](ai.md#teamwork) ask AI for anything. It closes when its owner is eliminated or replaced by AI.
- When your turn begins, the banner changes to **Your turn** with a sound, and shows money received and what [woke](scheduling.md#rest).
- A [teammate's turn](multiplayer.md#teammate-information) replaces **Waiting** with their name and live view. A [disconnect pause](multiplayer.md#disconnects) keeps plain **Waiting**.

**12.37** On a shared device follow the [handoff rules](visibility.md#playback).

| Next player | Screen |
| --- | --- |
| An opponent, or an opponent had control in between | Cover the board and every private panel first, then name the next player and show **Ready**. Then play what they have not seen |
| A teammate, with no opponent in between | Keep the board, hide balances, orders, purchases, private notes and the open unit card, then name the player and show **Ready** |

- The covered screen is the same for every handoff. It never says why control changed, how long the last turn took or whether a hidden turn passed.
- Camera, selection, overlays, log and settings such as **Avoid overwatch** are kept for each player and return with them.
- While hidden AI turns run between opponents, the board stays covered.

## Votes and notices

**12.38** Open [votes](multiplayer.md#votes) sit in a small tray at the right edge. They never cover the board, take focus or stop play. Each shows the question, your own vote, and Yes and No, plus a way to withdraw an approval. Only players asked to vote see it.

- Show only that the vote is open and your own answer. Never show counts, names of those missing or who refused. A closed vote says only **Passed** or **Closed**. **Closed** covers refusal, expiry and lapse alike, so it never says which (**[M12](../reviews/round-12-audit.md#findings)**).
- Ticks left on a vote, its end and when you may propose again change only at a [forecast refresh](visibility.md#forecast). This includes an AI's refusal at a hidden check. A vote cast on a proposal that has already expired unseen is taken without comment (**[M12](../reviews/round-12-audit.md#findings)**). Votes in real time, such as [pauses](multiplayer.md#agreed-pauses), show seconds.
- An [AI surrender offer](ai.md#votes-and-surrender) uses the same tray, for the opposing humans only, with **Accept** and **Play on**.
- Surrender and leaving ask for confirmation and state the effect, such as counting as a loss or handing the position to AI.
- On a shared device each player sees and answers votes only while in control.

**12.39** Short notices follow the rules that decide who may know.

| Event | Notice |
| --- | --- |
| [Disconnect](multiplayer.md#disconnects) | Everyone sees who is disconnected, at once. Never that a pause has begun, nor time used or left |
| AI takeover or return | Teammates at once, opponents at a [forecast refresh](visibility.md#forecast) |
| The player who dropped | On return, their own remaining pause time |
| [Elimination](victory.md#result-order) | "Player eliminated" with the name only. No cause, place or attacker, and the same sound and length each time |
| Your own elimination, online | What you may [still watch](multiplayer.md#spectators-and-eliminated-players), with buttons to stay or leave |
| [Idle vote](multiplayer.md#idle-turns) | Voters see an unnamed player on a hidden turn. Only the idle player sees the 60-second override |

**12.40 Default** A signal wheel offers the four [team signals](ai.md#teamwork) (**11.28**). Point at a place or unit, then choose. The signal shows on teammates' boards and minimaps in the sender's color and emblem until answered, replaced or closed.

- An AI teammate's Yes or No shows beside its emblem. Humans can answer the same way.
- A [destination mark](ai.md#teamwork) (**11.30**) is a flag on the board, set from the passenger's card and joined to the craft by a thin line. The card says when the AI cannot reach it.
- Signals go through at any time, including while waiting. On a shared device use them only while in control.

## Menus and lobby

**12.44 Default** The main menu has Continue, Skirmish, Shared device, Online, Lessons, Map editor, Replays, Unit Directory and Settings. Continue opens the latest resumable match, and other saves sit behind it. New players see Lessons first.

**12.45** One [lobby](multiplayer.md#joining) screen serves skirmish, shared device and online play.

- **Seats** Each seat shows a player or AI, color, emblem, team, start and Ready mark. An AI seat has [difficulty and personality](ai.md#personalities) controls for the host. Everyone else can read them. A **Random** personality reads Random.
- **Map** Preview, size, seats, version, maker and any [warnings](maps.md#validation), including **Uneven**. Uneven teams have a separate mark.
- **Settings** Fog, [turn timer](multiplayer.md#match-settings), starting money and tick limit, plus [AI speed](ai.md#pace) and, online, disconnect pause length and spectating. Every online lobby shows AI speed, even without AI seats.
- Any change clears Ready marks and briefly highlights what changed. The host sees why the match cannot start yet.
- Online adds the invitation and code, and shows who [runs the match](../architecture/online.md#who-runs-a-match), with the warning label when a player hosts (**13.21**). A match with AI in every seat [warns](ai.md#maps-and-test-play) when no tick limit is set.

**12.46 Default** Settings have their own page, grouped as Player, Display, Camera, Controls, Playback, Accessibility, Sound and Match help. They are open from every menu and during a match, apply at once and belong to the person, not the match. Player holds your name and color for the next match. Match help holds second press and overlay defaults. Online, changing a setting never stops the [turn timer](commitment.md#deadline).

**12.47** [Saves](multiplayer.md#saves) are automatic, so there is no save button. Quitting says that the match is saved and what happens next, such as counting as a [disconnect](multiplayer.md#disconnects) online. Online saving gives no cue during play.

- The list of saves shows map, players, date and who must return, never whose turn it is or anything else hidden. For a shared device, resuming opens the **Ready** screen.
- **[M5](../reviews/round-12-audit.md#decisions)** On one device, alone, shared or watching AI only, opening the menu pauses the match, its [turn timer](commitment.md#deadline) and any animation. Cover the board while it is open, except when watching AI only, so a pause gives no time to study it. On a shared device only the player in control can open it, and closing it shows **Ready** for that player first. Online the menu never pauses anything, and only the player who opened it sees their board blurred.
- An [agreed pause](multiplayer.md#agreed-pauses) covers the board for everyone and never says whose turn it was. Resuming shows the 10-second countdown.

## Results and replays

**12.48** [Results](results.md#summary) open with the outcome and reason, then one row per player with emblem, team, state and totals. Buttons watch the replay, pin it, return to the lobby or leave. Show no score, ranking or best player. Personalities drawn at random and hidden totals appear only here.

**12.49** [Replays](results.md#totals) have play, pause, speed, a jump timeline and a view switch between the whole board and each player. Jumping shows events after the match only, so nothing needs hiding. **Default** Marks on the timeline show attacks, captures and eliminations.

- [Spectators](multiplayer.md#spectators-and-eliminated-players) use the same screen without the future part, and with a steady label naming the 12-tick delay. Money and orders stay hidden until the match ends. Players see that spectators are allowed and how many there are.
- An eliminated player's screen shows either the team's live view or their frozen map, labeled as such.

**12.50** [AI-only matches](ai.md#maps-and-test-play) use the replay screen live, with pause, speed, stop and every view, including balances and orders. A **Random** personality stays Random until the results.

## Map editor screens

**12.51 Default** The [editor](maps.md#editor) uses the match camera and inputs, with height shading always on.

| Place | Shows |
| --- | --- |
| Left | Tools: terrain, height, buildings, units, Oil Wells, select, stamps and symmetry, with brush size |
| Right | Properties of the selection, or of the map when nothing is selected |
| Top | Name, version, undo, redo, Save and Test play |
| Bottom | Errors and warnings, updated as the map changes. Choosing one moves to its tile |

- A small tag at the tile cursor names the land under it, what stands there, whose it is and the tile's position.
- An [alert](maps.md#editor) for removed objects names them and offers to undo that edit. It stays until dismissed or until the next edit.
- Symmetry shows its center lines and previews every copy before the edit.
- The random map panel shows size, seats, start, water, hills, forest and the seed, and says so when no map fits.
- Test play opens a short form for seats and settings, and one button returns to the editor.
- On a gamepad, tools, shape, brush size, seat and Test play sit on a wheel, and one button reaches the panels. Everything works, though mouse and keyboard are faster.

## Lessons

**12.52 Default** [Lessons](ai.md#single-player) (**11.42**) show one short instruction at a time in a corner panel, with the matching button or tile highlighted. The next step comes when the player has done it, never on a clock.

- Text follows the input device in use and names each control. Every step also has a **Show me** button that moves the camera and repeats the highlight.
- Players can still do anything the rules allow. If a choice makes the step impossible, offer to restart the lesson.
- Teach the timeline, Waiting, **Rest**, overlays and the Unit Directory where they first matter.
- No timer runs in a lesson. Skip and restart are always on screen.
