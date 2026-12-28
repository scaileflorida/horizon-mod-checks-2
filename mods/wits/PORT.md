# Port: WITS (What is this structure?)

- Original: WITS 1.4.3+26.1, NeoForge, Minecraft 26.1, https://modrinth.com/mod/wits
- Licence: MIT / MIT -> publishable (this pack stays private)
- Horizon pin: 0342a42bd8279d6d5ba4b06ef6f3271b797f5667
- Shape: native route (three mixins)
- Scope of this version: everything the original does.

## Parts list

Every file of the original, at the commit in `MOD.md`.

| Part | In the original | Covered by |
|---|---|---|
| Command `/wits`, for everyone | `WITSCommand` | B1, B2, B5 |
| Command `/witsop <dimension> <location>`, for operators | `WITSCommand` | B3, B4 |
| The search | `WITSCommand.listStructuresAtSpot` | B6, B7, B8 |
| The answer's text | `WITSCommand.listStructuresAtSpot` | B9, B10, B11 |
| Who sees the answer | `sendSuccess(.., !isPlayer())` | B12 |
| Loader start-up | `WITS`, `Main` (Fabric, NeoForge), `GeneralUtils` | not needed: only registers the commands |
| Settings, items, blocks, tags, recipes, language files, tick code | none | |

## Behaviour

Evidence: `observed:` `data:` `docs:` `author:` `vanilla:` `assumed:`.
Status: `todo`, `coded` (written, nothing shows the game calls it), `done` (a test fires its hook, or it was played),
`adapted` (differs from the original, or may), `blocked` (Horizon lacks something), `dropped` (left out on purpose).
Proof: `rule:test_name`, `host:test_name`, `played:BUILD what was seen`. `done` needs `host:` or `played:`;
rows without `played:` are delivered as never seen in the game.

| ID | Behaviour | Evidence | Horizon home | Proof | Status |
|---|---|---|---|---|---|
| B1 | `/wits` works for every player, no permission | observed: original source (`LEVEL_ALL`) | `register_commands` | played:0342a42 steps 1 and 13 of TESTING.md, in 1.4.3-horizon.1 | done |
| B2 | It looks at the block the player it runs as stands in, in the dimension it runs in; without a player at 0 0 0 | observed: original source | `run_mod_command` | played:0342a42 steps 2 and 10 of TESTING.md, in 1.4.3-horizon.1 | done |
| B3 | `/witsop` needs operator level 2 | observed: original source (`LEVEL_GAMEMASTERS`) | `register_commands` | played:0342a42 step 13 of TESTING.md, in 1.4.3-horizon.1 | done |
| B4 | It takes any dimension and a position, `~` and `^` included, and looks at the block that position is in | observed: original source | `register_commands`, mixin `open_dimension` | played:0342a42 twin run, the same as Java: a stronghold, a fortress and a bastion from the overworld, an End city, as typed in the console | done |
| B5 | Both commands return 1, with or without structures | observed: original source | `run_mod_command` | played:0342a42 step 15 of TESTING.md, in 1.4.3-horizon.1 | done |
| B6 | A structure counts when the box of its start holds the block; being in one of its pieces isn't needed. That box changes once its chunk was saved and read back: a village loses the height kept free above it, a shipwreck moves to where it lies | observed: original source; vanilla: `StructureStart.loadStaticStart` | mixins `find_starts`, `located`, `sold_maps`, `came_at_once`, `search::read_back` | played:0342a42 step 4 of TESTING.md, in 1.4.3-horizon.1; `tools/wits/boxes.py`, 19 kinds, 128 of 133 the same as Java, the rest differ in Minecraft 26.4 itself | done |
| B7 | Two overlapping starts of one structure are listed twice | observed: original source | mixin `find_starts` | rule:every_start_gets_its_own_line played:0342a42 step 14 of TESTING.md, in 1.4.3-horizon.1 | done |
| B8 | The answer needs no visit: a place nobody has made is answered from its terrain, and a dimension opens when it is asked about | observed: original source; vanilla: `StructureManager` | mixins `find_starts`, `open_dimension` | rule:a_read_nobody_answers_is_not_an_empty_answer played:0342a42 twin run, the same as Java: ground nobody has made, beside ground that is used; the Nether asked first and again much later | done |
| B9 | "There's no structures at your location." or "at the location." | observed: original source | `lib.rs` | rule:a_spot_without_structures_says_so played:0342a42 steps 1 and 7 of TESTING.md, in 1.4.3-horizon.1 | done |
| B10 | "Structure(s) at your location:" or "Structure(s) at x, y, z:", then a line for each structure | observed: original source | `lib.rs` | rule:every_start_gets_its_own_line rule:witsop_names_the_position played:0342a42 steps 2 and 6 of TESTING.md, in 1.4.3-horizon.1 | done |
| B11 | Each line is ` -` and the name in green inside gold square brackets; a click copies it, a shift-click inserts it, with a tooltip | observed: original source; vanilla: `ComponentUtils.copyOnClickText` | `lib.rs` | played:0342a42 step 3 of TESTING.md, in 1.4.3-horizon.1 | done |
| B12 | An answer to something other than a player also goes to the operators | observed: original source | `run_mod_command` | played:0342a42 twin run, the same as Java: from a command block | done |
| B13 | The order of several structures is not fixed; here the chunk's own order | observed: original source (a hash map) | mixin `find_starts` | | adapted |
| B14 | With regions on, both commands answer for any place and any player, whichever region holds them. Only an `execute` that names two players or tests one first, such as `at A as B`, finds nobody when they are in different regions. Horizon's own commands have the same limit | vanilla: one thread holds every place | mixins `find_starts`, `places`, `answers`, `about_whom`, `sent_along` | played:0342a42 `tools/wits/whom.py` and `tools/wits/passing.py`, Java beside Horizon with regions on | adapted |
| B15 | A place past the edge of the world: the command breaks with "An unexpected error occurred", and `execute store` stores nothing. Minecraft 26.4.1 words the rest of that line differently than 26.1.2 | played in the original: the twin run at 40000000 64 0 | mixin `answers` | played:0342a42 twin run, the same as Java but for Minecraft's own words | done |

## Libraries

| Library | What this mod uses from it | Decision and reason |
|---|---|---|
| none | | |

## API gaps

| Rows | What is missing | Counterpart in NeoForge or Fabric | Request |
|---|---|---|---|
| B4 | A mod command's dimension argument refuses a dimension that isn't open yet | `DimensionArgument.getDimension`, where every dimension is open | not asked |
| B14 | A mod command runs in the sender's region, which holds only its own chunks. Horizon gives a block command to the region that holds the block, but not a mod's | none: Java has one thread | not asked |
| B7, B8 | `LevelRef::structures_at` merges starts of one structure, and gives up when the server doesn't hold a start in memory, such as after reopening a world | `StructureManager.startsForStructure` | not asked: the pack is private |

## Speed and threads

The mod does nothing until someone uses a command, except that it notes which chunks come and go, and looks at one yes or no
each tick. What is being asked is kept per thread. What regions share is in `tools/twin/scripts/wits/shared.toml`, with why it is
safe. With `[regions]` on, each region answers every question itself without waiting for another (B14).

## Debt

| What | What goes wrong if nobody returns to it |
|---|---|
| Only one Horizon build fits | The build must be kept, or the mixin checked again on the next one |
