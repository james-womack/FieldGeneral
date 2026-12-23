# Saves, replays and maps

[Index](../INDEX.md) · [R13](../rounds/13.md) · [Saves](../rules/multiplayer.md#saves) · [Results and replays](../rules/results.md) · [Map sharing and versions](../rules/maps.md#sharing-and-versions)

All items are **Default** unless marked.

## Saves

**13.28** One compressed binary file per match, written by the `store` crate.

**Stage 2** Files are binary but not compressed yet. With 480 units and buildings one record takes 131 KB and 10 ms on the development computer, so compression would only save space. Look again when replays or online copies need it. The record for the replay comes with replays.

| Part | Contents |
| --- | --- |
| Header | File type, format version, game version, rules version and a checksum. Also what the [save list](../rules/screens.md#menus-and-lobby) shows, and nothing hidden |
| Match | Exact map and balance values, full [state](simulation.md#state), start of the open group and its actions for [undo](simulation.md#undo) |
| Players | Each seat's forecast, shown log and [held events](information.md#release), team and private notes |
| AI | [Seeds, memory and plans](ai.md#memory-and-saved-state) for every seat |
| Session | [Session records](simulation.md#what-is-recorded), such as clocks left and pauses used |
| Record | Commands and shown events so far, for the replay |

- **When** After every group commits. On one device also after each [permanent action](../rules/multiplayer.md#saves), and on quitting. Online also when a match freezes mid-group.
- A save is one full state plus small records added after it. Write a new full state about every 50 groups and on quitting, to a new file that is checked and swapped in, so a crash leaves the old or new save whole. Writing everything after each group would alone take longer than the [1-second wait](ai.md#work-budget) (**[N14](../reviews/round-13-audit.md#findings)**).
- **Stage 2** Each small record holds everything that changes, not only the difference, so loading recalculates nothing. It is on the disk before anyone is shown its result. The last record may be cut off by a crash and is then dropped, since nobody saw it. Any other damage refuses the save instead of offering an older state. Every accepted order is saved, not only permanent ones.
- Records from hidden AI groups may be written together, always before anything after them is shown. After a crash in between, the same groups run again with the same result. Show only one save per match and never offer an older one.
- Saving runs beside play and gives no cue.
- For an online match each player's game keeps only a small entry for the save list, with the relay's address and nothing hidden.
- An unresumed online save [expires](../rules/multiplayer.md#saves) after 30 days by the relay's date. The relay then lets every seat fetch the sealed copy for 30 more days. The player's own game opens it, ends the match and shows results and replay.

## Protection of saves

**13.29** What each kind of storage can promise.

| Where | Protection |
| --- | --- |
| [Dedicated server](online.md#connections-and-codes) | Saves stay on the server. Players receive only their own view |
| Player host | No file. While the match runs, the host's computer can read it, as the [approved exception](online.md#who-runs-a-match) says |
| Other players in that match | The key, without a copy |
| Relay | A [sealed copy](online.md#when-the-host-leaves), without its key |
| One device | Not encrypted. A player who opens the file only spoils their own match. The checksum finds damage, not cheating |

## Replays

**13.30** A replay stores the start, every [match command](simulation.md#what-is-recorded), the shown events for every view and a full state about every 50 groups for jumping.

- **Playback shows the stored events and never recalculates.** Later changes to rules, balance or AI therefore cannot alter an old replay, which [pinning](../rules/results.md#summary) needs. The cost is a larger file, to be measured.
- `tools` can recalculate a replay from its commands in the same rules version and compare. This is a test, not something players need.
- When a match ends, the host sends each player the complete replay. Before then a player's computer holds only their own view. A player who is away can fetch it for 30 days after the end from a dedicated server, or as the sealed copy from the relay.
- Keep the last 20 and every pinned one.

## Maps

**13.31** One readable text file per map version, in [RON](https://crates.io/crates/ron) with rows of symbols for terrain and height, so versions can be compared.

- Contains format version, permanent map ID, numbered version, name, maker and earlier makers, size, terrain, heights, bridges, Oil Wells, buildings, units, seats, team areas and generator settings if any. A reserved, empty **triggers** list leaves room for [scenarios](../rules/ai.md#after-the-first-playtest).
- **Stage 3** [Format 1](../../crates/maps/src/file.rs) holds what the game has so far: IDs, names, size, terrain, buildings, units, seats and the empty triggers. Heights, bridges, Oil Wells, team areas and generator settings each come with their stage as a higher format and a conversion step. The game's own map is [such a file](../../crates/maps/data/crossroads.ron).
- **Library** One folder per map with its last [10 versions](../rules/maps.md#sharing-and-versions). The [automatic backup](../rules/maps.md#editor) every 3 minutes (**provisional**) is a separate file and never becomes a version by itself.
- **Conversion** Each format version has one small step to the next. Opening converts in memory and leaves the old file alone until Save. A map from a newer game is refused with that reason.
- A map that breaks a changed rule still [opens in the editor](../rules/maps.md#sharing-and-versions) with its errors marked. Unknown unit or terrain names are kept and marked, not dropped.
- **Safety** Treat every received file as untrusted: at most 1 MB, sides within limits, short plain text, no paths or scripts. Run all [checks](../rules/maps.md#validation) before Ready.
- A lobby names a map by a fingerprint of its contents, so everyone surely has the same one. **Stage 3** On a LAN the host sends the whole file instead. The guest's game checks it before the host can start, and later refuses a match on any other ground.

## Versions

**13.32** Three separate numbers: game version, **rules version** (raised when the same commands could give another result) and format version for each file type.

| After an update | Result |
| --- | --- |
| Saved match | Keeps the [map](../rules/maps.md#sharing-and-versions) and balance values it started with. Corrected rules code applies from then on, and the player is told |
| Records added after the last full state | They hold results, not only commands, so they convert like the rest. Falling back to an older state would take back a shot or reveal, which [9.30](../rules/multiplayer.md#saves) forbids |
| Online play | Everyone needs the same game version, including to resume |
| Replays | Play as stored |
| Maps and settings | Converted as above |

Convert saves from every release of the last 60 days and at least the previous one (**provisional**), so two quick updates never strand a match that may still [resume](../rules/multiplayer.md#saves) (**[N17](../reviews/round-13-audit.md#findings)**). A replay continued under new rules cannot be recalculated as a whole, but still plays as stored. Before the first playtest, saves may break between milestones.

## Random maps

**13.33** The [generator](../rules/maps.md#random-maps) is a list of whole-number steps with its own version: heights, water, terrain, starts, sites, then bridges and roads.

- Seed, choices and generator version fully decide the result. A failed check retries with a number derived from the seed, up to 200 times (**provisional**), then reports that the choices allow no map.
- Changing any step raises the generator version. Old seeds may then give other maps, while saved maps stay as they are.
- The seed box shows version and seed together, so a shared seed from another version is recognized.
