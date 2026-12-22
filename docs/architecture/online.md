# Online play

[Index](../INDEX.md) · [R13](../rounds/13.md) · [Teams, saves and joining](../rules/multiplayer.md) · [Fog](../rules/visibility.md) · [Screens](../rules/screens.md)

## Who runs a match

**13.21** A player can host a match on their own computer. A separate **Dedicated Server** program can instead run whole matches, meant for tournaments and similar events, or only relay the traffic of a match that a player hosts.

- **Tradeoff** The computer that runs a match must hold everything in memory: every position under fog, the seeds, AI plans and saves. A player who hosts can read all of it with common tools, and no design can prevent that. Encryption only helps while the match is not running.
- Only a dedicated server that is not one of the players keeps all of this from every player.
- **Approved revision** of [9.25](../rules/multiplayer.md#disconnects) and [9.30](../rules/multiplayer.md#saves) for player-hosted matches only. The game never shows hidden information to the host, and stored files are encrypted against casual opening.
- Every lobby shows who runs the match. A player-hosted one says: "This match runs on Alex's computer, which could show or change anything in it. If Alex leaves, another player's computer takes over." Players see it before they can be Ready. Spectators, late joiners and people resuming a save see it before they enter (**[N2](../reviews/round-13-audit.md#decisions)**).
- **Anything** means what it says: positions, orders, balances, seeds, AI plans, private and team notes, votes, results, timers and what spectators see.
- The lobby also names the relay or Dedicated Server by its address and says that its operator must be trusted. A relay operator who also plays holds both the [copy and its key](#when-the-host-leaves), and nobody can check that a server far away runs the real program.
- Declined: a server run by the owner for every online match.

## When the host leaves

**13.25** The match goes on under [9.25](../rules/multiplayer.md#disconnects). On a dedicated server nothing changes, since the host only controls the lobby. In a player-hosted match the relay keeps a sealed copy that it cannot open, and the players hold its key (**[N1](../reviews/round-13-audit.md#decisions)**).

- At the start the host gives every seat the match key directly, and later to a [newcomer](../rules/multiplayer.md#joining). Spectators and the relay never get it.
- The host sends the relay a full encrypted [save](storage.md#saves) now and then, and small encrypted records in between. It shows a result only after the relay confirms that everything before it arrived. [Accepted actions](../rules/multiplayer.md#disconnects) therefore survive a sudden drop, and nobody else sees any traffic. Hidden AI turns can share one record.
- The relay replaces an old copy only once the new one is complete. The host's computer keeps no file of its own.
- The relay gives the copy to one player in two cases: the host has been gone for 15 seconds (**provisional**), or a [saved match](../rules/multiplayer.md#saves) resumes under its normal rules without that host. When the match ends, every seat may fetch it.
- For this the relay also holds the seats' public keys, the order in which they may take over, who may still do so, and when play stopped. The host updates these when a player is eliminated, leaves or is replaced, and the relay shows them to nobody (**[N6](../reviews/round-13-audit.md#findings)**).
- The connected surviving human who has been in the match longest takes over, then an eliminated human with a surviving teammate. Everyone sees the same short **Reconnecting** screen, which never says whose turn it is. Clocks stand still meanwhile. The turn timer goes on from the last record, so the host adds one every 5 seconds (**provisional**) during a person's turn.
- A host who leaves on purpose hands over at once. Their [surrender or AI replacement](../rules/multiplayer.md#surrender) then follows as for anyone.
- During an [agreed pause](../rules/multiplayer.md#agreed-pauses) or while frozen, nobody takes over. Otherwise each player who left for the night would hand the whole match to the next one.
- Each takeover raises a counter kept by the relay. A former host who returns joins as an ordinary player, so two copies can never both go on. A host that loses the relay stops the match at once and does not count the others as disconnected.
- **Relay restart** Copies, order and counters are on its disk. Everyone reconnects by themselves, and the 15 seconds and all clocks start only once the relay has been back for 30 seconds (**provisional**). If its disk is lost, matches it held are lost.
- The new host's computer could then reveal hidden information as the old one could, and the lobby label says so. Knocking a host offline therefore helps only the next player in line, who could then see everything. It cannot be prevented, only made visible, so everyone is told who took over.
- **Not standard** An iroh relay only passes traffic and stores nothing. Copies, takeover order, counters and lobby codes are the game's own service beside it, built in [stage 6b](plan.md#stage-6b--online).
- **Declined** Copies with the players and the key on the relay, approved at first and then replaced by N1. Freezing until the host returns, since a losing host could stall by quitting. Splitting the key between players, approved at first and then replaced, since a single opponent could open the copy and one player returning alone could not.

## Relay and cost

**13.22** All online traffic goes through a relay the owner runs, so players never see each other's internet addresses. The relay is the Dedicated Server program in relay mode, on one small rented machine.

- **Cost** About $6 a month for the smallest suitable machine, plus upkeep ([DigitalOcean](https://www.digitalocean.com/pricing/droplets) $4–12, [Hetzner](https://www.hetzner.com/cloud/) from €5.49, both checked 2026-12-22). A domain name for encrypted web addresses is extra. A turn-based match sends little data, and that the smallest machine is enough is an estimate.
- The relay passes [encrypted traffic](https://docs.iroh.computer/concepts/relays) it cannot read. Its operator can see addresses and connection times.
- If it is down, no new or running online match can connect. Offline play never needs it.
- Anyone can run their own copy for an event and choose its address in the lobby.
- Declined for the playtest: free public relays, a paid iroh plan and direct connections.

## Identity and privacy

**13.23** The game creates a secret key on each computer and players choose a display name. No account, email or password.

- The key proves who a returning player is, for [reconnecting](../rules/multiplayer.md#disconnects), [saves](../rules/multiplayer.md#saves) and seats. Another computer needs a copy of it, so Settings can back it up and restore it. Without the key the seat cannot be reclaimed, and the usual [AI takeover](../rules/ai.md#takeover) applies.
- A host or dedicated server stores the display name, public key and match data, and nothing else about a person. It deletes them 30 days after the match ends, so everyone can fetch the replay. A match nobody resumes [ends after 30 days](../rules/multiplayer.md#saves), so its data lasts 60 days at most (**[N4](../reviews/round-13-audit.md#decisions)**). The relay stores the [sealed copy, seats' public keys and takeover order](#when-the-host-leaves), which it cannot read as a match, and keeps connection logs for at most 7 days (**provisional**).

**13.49** Nothing is sent automatically. After a crash or on request the player can save a report file, see what it holds and send it themselves.

- A report holds the game version, settings, recent errors and, only if the player agrees, the match. During a match it warns that the file may contain hidden information, and in an online match it holds only the player's own view.
- Declined for the playtest: automatic reports and Steam accounts.

## Connections and codes

**13.24 Default** Clients talk only to the host, and the host only to clients. Use [iroh](https://docs.rs/iroh/1.7.0/iroh/) 1.7, which encrypts every connection from end to end and proves each side's [key](#identity-and-privacy). Its direct routes are [switched off](https://docs.rs/iroh/1.7.0/iroh/endpoint/struct.Builder.html), so only the relay carries traffic. Start from its `Minimal` preset, since the default one also uses the iroh makers' servers. A small [local test](../reviews/round-13-audit.md#experiments) confirmed relay-only traffic on one computer. Prove it between homes in a [test](plan.md#stage-6b--online) before building the rest.

- **Lobby code** Eight letters and digits without lookalikes, given by the relay when a lobby opens and gone when it closes. The relay limits guesses. An invitation is a link with the relay address and code.
- **Messages** Compact binary through the `net` crate. Every message has a size limit and is checked as untrusted. The first exchange compares game version, and everyone must match exactly.
- **Lost connections** Client, host and relay exchange a short message on a fixed beat. In the local test iroh had not reported a stopped relay after 60 seconds, so its own signal is too slow for a 15-second rule.
- **Orders** The client sends a command with its running number and shows the result only when the host answers. It never guesses a result, because contact would expose the guess.
- Maps go through the host with a size limit and full [checks](storage.md#maps) on arrival.

**Dedicated Server modes** One program without graphics, for Windows and Linux.

| Mode | Does |
| --- | --- |
| Relay | Carries traffic, gives lobby codes, holds [sealed copies](#when-the-host-leaves) |
| Match | Also runs whole matches with full protection. The lobby shows it as the place where the match runs |

The owner's rented relay may offer both. Running matches there costs nothing extra while the machine is large enough, and would give those players the full protection. Off by default, as decided in 13.21.

A player-hosted match can also be altered by its host. Events with something at stake should use Match mode.

## LAN play for testing

**Decided at stage 2** Until [stage 6b](plan.md#stage-6b--online), two computers on one home network can play a match for playtesting. This is an exception to [13.22](#relay-and-cost), which sends all online traffic through a relay.

- One player hosts and the other enters the host's address. They connect directly, so each can see the other's local address. No relay, lobby code or account.
- The host's `session` runs the match and sends the other player only their own [view and shown events](information.md#views), as it will online. The [player host exception](#who-runs-a-match) applies: the host's computer holds everything.
- Not encrypted, so use it only on a network you trust.
- The host keeps no save, [as online](storage.md#protection-of-saves), so closing the host's game ends the match.
- If the connection drops, the match waits and the same player can join again. No AI takeover, host change, votes or spectators.

## Reconnecting

**13.25 Default** A returning player proves their key, then receives their view [as last shown](information.md#views), their unshown events and, during their own group, its remaining time and undo list. They get only what their [position could see](../rules/multiplayer.md#disconnects). No history of hidden turns is sent.

**Host duties** in the lobby pass to the person who joined earliest. After the start the host's only remaining power is running the match, since [settings lock](../rules/multiplayer.md#match-settings).

## Clocks

**13.26 Default** The session keeps all real-time clocks and none reach the simulation. Clients show an estimate, and the host decides.

| Clock | Stops during |
| --- | --- |
| [Turn timer](../rules/commitment.md#deadline) | Playback before it starts, sighting, contact and overwatch pauses, playback of an AI's own moves, disconnect and agreed pauses, menu on one device |
| [Playback limit](../rules/presentation.md#playback), 20 seconds | Disconnect and agreed pauses. Ends at AI takeover |
| [Sighting, contact and overwatch pauses](../rules/presentation.md#motion) | Disconnect and agreed pauses, menu on one device. **Continue** ends them |
| [Disconnect total](../rules/multiplayer.md#disconnects), per player | Any time except that player's own playable group. Also agreed pause |
| [Idle clock](../rules/multiplayer.md#idle-turns), 5 minutes, and the 60-second override | Playback, disconnect and agreed pauses |
| [AI wait](../rules/ai.md#pace), 1 second | Menu on one device. It starts when a group commits |
| [Pause and joining votes](../rules/multiplayer.md#votes) and the wait to ask again, 60 seconds each | Nothing further |
| [Resume countdown](../rules/multiplayer.md#agreed-pauses), 10 seconds | Nothing further |
| Save age, 24 hours and 30 days | Nothing. Counted by date on the relay or dedicated server, never by a player's computer |

A frozen match, a host change and a relay outage stop every clock except save age (**[N19](../reviews/round-13-audit.md#findings)**).

- A client reports when its playback ends. The host stops waiting after 20 seconds whatever the client says.
- A command counts if it reaches the host before expiry. Show the timer slightly early to allow for travel, never longer than the host's.
- The host keeps clock values as time left, so a sleeping computer or changed system date cannot add time.

## Spectators

**13.27 Default** The host holds spectator events until the match is [12 ticks](../rules/multiplayer.md#spectators-and-eliminated-players) further on, then sends them. Nothing newer leaves the host. The rest goes out at match end. A key that has held a seat is refused as a spectator, and the reverse. A person could still return under a new key, which no design without accounts can prevent.
