# Port: Crafting On A Stick

- Original: Crafting On A Stick 26.4-1.0, NeoForge, https://www.curseforge.com/minecraft/mc-mods/crafting-on-a-stick
- Licence: GPL-3.0 / GPL-3.0 -> publishable (this pack stays private)
- Horizon pin: 0342a42bd8279d6d5ba4b06ef6f3271b797f5667
- Shape: native, with two mixins
- Scope of this version: everything the original does, but for Curios and the recipe viewer.

## Parts list

Every file of the original, at the commit in `MOD.md`.

| Part | In the original | Covered by |
|---|---|---|
| Nine items, their names and stack size | `CoasItem`, `ItemOnAStick.getName` | B1, B2 |
| Creative tab | `CoasNeoForge` | B3 |
| 18 recipes | `data/crafting_on_a_stick/recipe` | B4 |
| Models, pictures, 21 translations | `assets/crafting_on_a_stick` | B5 |
| Using an item | `ItemOnAStick.use`, `openContainer` | B6 |
| Menus and how long they stay open | `CoasItem` (`stillValid`), `DummyContainerLevelAccess` | B7, B27 |
| The crafting table's storage | `CoasItem.onContainerClosed`, `getWorkbenchContent` | B8, B9, B18, B21, B22 |
| Anvil wear | `CoasItem.damageAnvil`, `createAnvil` | B10 |
| The key | `CoasKeyMappings`, `CoasClient` | B11, B25 |
| The wheel | `CoasWheelScreen`, `RoundWheelLayout`, `ListWheelLayout`, `WheelPolygon` | B12, B13, B19, B20 |
| The message from the wheel to the server | `SBOpen`, `IWheelItem` | B14 |
| Settings | `NeoForgeConfigIntegration` | B9, B13, B17, B26 |
| Curios slot | `CuriosIntegration`, `data/curios`, `textures/slot` | B15 |
| JEI | `CoasJei` | B16 |
| Unused in the original | `PolygonalWheelLayout` | not needed |
| Loader start-up and drawing helpers | `Coas`, `CoasEvents`, `CoasClientEvents`, `NeoForgeIntegration`, `Ref`, `GuiGraphicsMixin`, `ColoredPolygonRenderState` | not needed: Horizon's own calls do this |

## Behaviour

Evidence: `observed:` `data:` `docs:` `author:` `vanilla:` `assumed:`.
Status: `todo`, `coded` (written, nothing shows the game calls it), `done` (a test fires its hook, or it was played),
`adapted` (differs from the original, or may), `blocked` (Horizon lacks something), `dropped` (left out on purpose).
Proof: `rule:test_name`, `host:test_name`, `played:BUILD what was seen`. `done` needs `host:` or `played:`;
rows without `played:` are delivered as never seen in the game.

| ID | Behaviour | Evidence | Horizon home | Proof | Status |
|---|---|---|---|---|---|
| B1 | Nine items, one to a stack, that don't burn as fuel | observed: original source | `data/*/horizon/item` | played:0342a42 the real game, December 27: a furnace with raw iron takes a plain stick as fuel and leaves a crafting table on a stick alone | done |
| B2 | The name is the block's name on a stick, translated | observed: original source | `data/*/horizon/item` | played:0342a42 the real game, December 27: in English, and in German where the block's half is translated and "on a Stick" isn't, as in the original's file | done |
| B3 | Own creative tab, nine items in the original's order, the crafting table as its picture | observed: original source | `horizon/creative_tab` | played:0342a42 the real game, December 27: the tab read slot by slot | done |
| B4 | 9 recipes make them from the block and a stick, 9 turn them back | data: files identical to the original's | `data/*/recipe` | played:0342a42 twin run, the same as Java: making them and turning them back | done |
| B5 | Looks and translations | data: files identical to the original's | `assets` | played:0342a42 the real game, December 27: all nine in the hand and in the inventory | done |
| B6 | Using one opens its menu where the player stands; the hand doesn't swing; using it again with a menu open does nothing | observed: original source | `Stick::use_item`, `State::open` | played:0342a42 twin run, the same as Java: each opens its menu; from the other hand, and on a block; used again while it is open | done |
| B7 | The menu stays open while the player carries that item (for an anvil, any of the three) and closes when they don't | observed: original source | `State::keep` | played:0342a42 twin run, the same as Java: thrown out of its own window; taken away by a command | done |
| B8 | Closing the crafting table puts the grid into the first carried crafting table on a stick without one; the next use puts it back into the grid. Shulker boxes go back to the inventory | observed: original source | `station_closing`, `State::open` | played:0342a42 twin run, the same as Java: a grid stays in the item and comes back; the first is full, so the second takes it | done |
| B9 | With `storeItems = false` the grid goes back to the inventory | observed: original source | `settings.rs`, `station_closing` | rule:values_are_read_and_unusable_ones_are_the_default played:0342a42 twin run, the same as Java: storeItems off, with room and without | done |
| B10 | Taking from an anvil wears a carried one with a chance of 0.12, never in creative: a damaged one breaks first, then a chipped one becomes damaged, then an anvil chipped. What it holds stays on it. The sound plays where the player stands | observed: original source | `anvil_craft_post` | played:0342a42 the real game, December 27: 266 things renamed wore it 39 times (32 expected, chance gives 22 to 42), each step in order, its name stayed, the menu closed when the last broke; the damaged one first; 38 times in creative, no wear. The sound wasn't listened to | done |
| B11 | The key V. A tap, or a single stick, opens the last pick or else the first carried | observed: original source | `wheel.rs` | played:0342a42 the real game, December 27: a tap opened the last pick | done |
| B12 | Held with two or more, a wheel: fades in after 4 ticks over 6, the last pick in the middle, all anvils as one, crafting tables with different grids apart. Letting go or a left click opens the one nearest the pointer | observed: original source | `wheel.rs` | rule:the_round_wheel_puts_the_first_in_the_middle_and_the_rest_clockwise_from_the_top rule:the_wheel_grows_past_its_size_and_settles rule:every_number_of_sticks_has_a_layout played:0342a42 the real game, December 27: faded in and grew, four sticks around the last pick, three anvils as one, two crafting tables apart, opened by letting go and by a left click; Escape opens nothing; everything taken away while it is up: the "no tool" text | done |
| B13 | A right click changes round to row and back, and keeps it in the settings file | observed: original source | `wheel.rs`, `settings.rs` | rule:a_changed_layout_keeps_the_rest_of_the_file rule:the_list_spreads_from_the_middle_with_the_extra_one_on_the_left played:0342a42 the real game, December 27: a right click made it a row and wrote `list` in the file, still there after a restart | done |
| B14 | The server opens the first carried stick that matches the pick, components included | observed: original source | `open_picked` | rule:the_hash_ignores_key_order_and_sees_every_value played:0342a42 the real game, December 27: of two crafting tables, the one with an apple in it was picked and the apple was in its grid | done |
| B15 | A Curios slot of its own | observed: original source | none | | blocked |
| B16 | JEI lists the sticks as crafting stations | observed: original source | none: the JEI port has no way in for other mods | | blocked |
| B17 | `storeItems` is read from the server's own file. It isn't sent to players, as Common settings never are in NeoForge | observed: original source (`ModConfig.Type.COMMON`) | `settings.rs` | played:0342a42 twin run, the same as Java: storeItems off | done |
| B18 | Leaving the game with a stick open drops the grid at the player's feet | observed: original source | Horizon | played:0342a42 twin run, the same as Java: leaving with a grid open and coming back | done |
| B19 | The wheel's tooltip follows F3+H | observed: original source | `wheel.rs` | played:0342a42 the real game, December 27: the id and the number of components are there with it on | done |
| B20 | The round wheel's outline has 360 points, and what is nearest the pointer is measured to them | observed: original source | `wheel.rs` | rule:every_number_of_sticks_has_a_layout played:0342a42 the real game, December 27: looked at | done |
| B21 | Stored items beyond the input slots go into the menu's other slots, over what is there. Only commands or other mods can make them | observed: original source | `State::open`, mixin `result` | played:0342a42 twin run, the same as Java: more stored than the grid holds | done |
| B22 | Dying with a crafting table open, without keepInventory, loses the grid for good | played in the original: twin run | `State::forget_died` | played:0342a42 twin run, the same as Java: dying with a grid open | done |
| B23 | Changing dimension closes the menu, and the grid goes back to the inventory, not into the stick | observed: original source (`isRemoved`) | `State::close_travelled` | played:0342a42 twin run, the same as Java: sent to the Nether with a grid open; with every other one open; storeItems off | done |
| B24 | The same with `[regions]` on. Horizon closes the menu before the player leaves and doesn't say why, so a mixin tells it | vanilla: one thread | mixin `leaving` | played:0342a42 twin run with regions, the same as Java | done |
| B25 | In Controls, the key is listed under a heading with the mod's name, below all of the game's keys. In Java it is among the game's own under Inventory. Horizon lists every mod's keys apart and doesn't let a mod change that list | observed: original source (`KeyMapping.Category.INVENTORY`) | `register`; Horizon: `horizon-client-render/src/options_ui/layout.rs` | played:0342a42 the real game, December 27: the page. A mixin on it was written and refused: E_MIXIN_NOT_REPLACEABLE | adapted |
| B26 | `storeItems` written in quotes, such as "false": in Java closing the crafting table then fails with an error, and what was in the grid is gone. Ours reads the word | observed: Java's ClassCastException in its log | `config_file.rs` | played:0342a42 both games with that file: Java loses the 5 diamonds, ours gives them back | adapted |
| B27 | With `[regions]` on, being teleported far away in the same dimension closes the menu. In Java it stays open. Horizon closes every menu then, a chest's too | vanilla: one thread; Horizon: `teleport_player_task`, `guest_close_menus_and_tell` | Horizon | | adapted |

## Libraries

| Library | What this mod uses from it | Decision and reason |
|---|---|---|
| Curios (optional) | A slot | Left out until Curios is in the pack (B15) |
| JEI (optional) | Crafting stations | Left out until JEI is in the pack and takes other mods (B16) |
| toml_edit 0.25 | In our own code: writes a changed setting without touching the rest of the file | From the Rust registry; the same as Drops and GeOre |

## API gaps

| Rows | What is missing | Counterpart in NeoForge or Fabric | Request |
|---|---|---|---|
| B6 | Opening a station in the player's own turn sends somebody else's items. Fixed in newer code (0d5d3d8d); here it opens at the end of the tick | `player.openMenu` | not asked |
| B23 | A station isn't closed when its player changes dimension, and a mod can't close one | `Player.remove` | not asked |
| B21 | Opening a station with something in its result slot | `ItemStack` in any slot of the menu | not asked |
| B25 | Listing a mod's key under one of the game's own categories in Controls | `KeyMapping.Category` | not asked |

## Speed and threads

The server does nothing until a stick is used, and the player's game checks one key per tick. What each player has open
sits behind one lock that every region shares and holds for a moment. Read from the code; with
regions on, each region opens the menus of its own players only (`ticks_here`), and one short list of who left for
another dimension is shared (`LEFT`). The whole twin run with many threads was last played on 0.3. What changed since then
was played situation by situation.

## Debt

| What | What goes wrong if nobody returns to it |
|---|---|
| Curios and JEI | Two parts stay missing after they are in the pack |
| The mixins fit one Horizon build only | The build must be kept, or the mixins checked again on the next one |
