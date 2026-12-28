# Wits-H

Tells you which structures you are standing in. A port of
[TelepathicGrunt's mod](https://modrinth.com/mod/wits) to Horizon, for Minecraft 26.4.1, built on
[DrDth's Horizon port](https://github.com/DrDth/wits-horizon).

- `/wits` lists the structures at your position. Click a name to copy it.
- `/witsop <dimension> <x y z>` does the same for any position in any dimension. Operators only.

The H stands for Horizon. The original is "WITS (What is this structure?)" by TelepathicGrunt.

It is a native mod made for one Horizon build, `nightly-2026-12-25-0342a42`. It won't build on another one. Only the
server needs it (or your own game, in single player). Players who join don't.

## Differences from the original

The codes match the rows in `PORT.md`.

- (B13) With several structures in one place, they can be listed in another order. The original has no fixed order.
- (B14) On a server with `[regions]` on, `execute at <player> as <another player> run witsop ...` finds nobody when the two are in
  different regions. The game's own commands have the same limit there.

`PORT.md` lists every behaviour and how it was checked. `MOD.md` says which versions it was made from.
