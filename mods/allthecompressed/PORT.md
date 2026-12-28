# Port: AllTheCompressed

- Original: AllTheCompressed 5.0.1, NeoForge, https://www.curseforge.com/minecraft/mc-mods/allthecompressed
- Licence: MIT / MIT -> publishable (this pack stays private)
- Horizon pin: 0342a42bd8279d6d5ba4b06ef6f3271b797f5667
- Shape: native, with four mixins
- Scope of this version: everything. The blocks made of other mods' blocks are there as in the original without those mods.
  Their recipes and looks come with each of those mods.

## Parts list

Every file of the original, at the commit in `MOD.md`.

| Part | In the original | Covered by |
|---|---|---|
| Which blocks, and their names | `Overlays`, `Mods` | B1, B15 |
| A compressed block's properties | `OverlayEntry`, `OverlayBlock`, `OverlayPillarBlock` | B2 to B9, B15, B16, B18 |
| Its item and tooltip | `OverlayBlockItem` | B10, B17 |
| Flint, blaze rod and antimatter blocks, creative tab | `ModRegistry` | B1, B11 |
| 1710 recipes and 4 for flint and blaze, their unlocking | `data/*/recipe`, `data/*/advancement` | B12 |
| Loot tables | `data/*/loot_table` | B13 |
| Fuel | `data/neoforge/data_maps/item/furnace_fuels.json` | B14 |
| Tags | `data/*/tags` | B5 |
| Models, pictures, 7 languages | `assets` | B20 |
| Picture maker for resource packs | `StackingSource`, `AllTheCompressedClient` | B19, B21 |
| Loader start-up and helpers | `AllTheCompressed`, `ResourceUtil`, `TranslationKey`, `package-info` | not needed |

## Behaviour

Evidence: `observed:` `data:` `docs:` `author:` `vanilla:` `assumed:`.
Status: `todo`, `coded` (written, nothing shows the game calls it), `done` (a test fires its hook, or it was played),
`adapted` (differs from the original, or may), `blocked` (Horizon lacks something), `dropped` (left out on purpose).
Proof: `rule:test_name`, `host:test_name`, `played:BUILD what was seen`. `done` needs `host:` or `played:`;
rows without `played:` are delivered as never seen in the game.

| ID | Behaviour | Evidence | Horizon home | Proof | Status |
|---|---|---|---|---|---|
| B1 | 95 blocks in nine sizes and 3 of its own, 858 in all | observed: original source | `horizon/block`, `names.rs` | played:0342a42 twin run, the same as Java: every block | done |
| B2 | Hardness, blast resistance, light, tool, friction, sounds, note and push reaction are the parent block's own | observed: original source (`ofFullCopy`); vanilla: `tools/block-facts` | `horizon/block` | played:0342a42 twin run, the same as Java: the note each block plays; pushed by a piston | done |
| B3 | None does what its parent does when touched, ticked or used: sand hangs, grass doesn't spread, sponge doesn't drink, magma doesn't burn | observed: original source (a plain block) | templates stone, basalt and glowstone | played:0342a42 twin run, the same as Java: hanging in the air; water runs around | done |
| B4 | Solid: stops water, suffocates, carries redstone, except glass, and glowstone and redstone blocks carry none | observed: original source | the nine solid tags, `causes_suffocation`, `horizon/block` | played:0342a42 twin run, the same as Java: stuck inside; water does not run in; redstone goes through | done |
| B5 | Tool, beacon, soul fire and soul speed tags of the parent | data: files identical to the original's | `data/*/tags` | played:0342a42 twin run, the same as Java: what each block counts as; under a beacon; fire on top | done |
| B6 | Compressed soul sand and honey slow walking, honey halves a jump | observed: original source; vanilla: `getSpeedFactor`, `getJumpFactor` | part `Slows` | played:0342a42 twin run, the same as Java: sliding over it | done |
| B7 | Lying logs show their bark on a map | observed: original source; vanilla: `mapColor` | part `Bark` | played:0342a42 the independent check read 246 lying and standing blocks: the same colours as in Java | done |
| B8 | Compressed magma glows, gives light 3, and only fireproof mobs come by themselves, or those of a spawner. Wandering traders, village cats and raids don't either. What swims isn't refused, but glow squids stay away from its light | observed: original source; vanilla: `isValidSpawn` | models, `mob_spawn_placement_check`, mixin `visitors` | rule:only_fireproof_mobs_spawn_on_magma rule:only_compressed_magma_is_hot played:0342a42 steps 6, 18 and 19 of TESTING.md, in 5.0.1-horizon.1; `tools/compressed-blocks/spawning.py`, in 5.0.1-horizon.2: no cat and no glow squid in 40,000 ticks, in Java and here, and on stone both came to both. Traders and raids use the same check of the game as cats and weren't played | done |
| B9 | Logs, basalt, bone, deepslate, hay and the blaze rod block turn with the side they are placed on. The compressed ones look the same whichever way they lie | observed: original source | template basalt, blockstates | played:0342a42 step 7 of TESTING.md; placed on every side in the independent check, in 5.0.1-horizon.1 | done |
| B10 | The tooltip says how many blocks are inside | observed: original source | part `Holds` | rule:counts_as_java_writes_them_there played:0342a42 step 3 of TESTING.md, in 5.0.1-horizon.1 | done |
| B11 | Own creative tab: the compressed blocks in the original's order, then flint, blaze rod and antimatter; a gold block 4x as its picture | observed: original source | `horizon/creative_tab` | rule:every_block_has_every_file played:0342a42 step 1 of TESTING.md, in 5.0.1-horizon.1 | done |
| B12 | Nine make one, one makes nine; antimatter itself has no recipe | data: files identical to the original's | `data/*/recipe` | played:0342a42 twin run, the same as Java: compress; decompress | done |
| B13 | Each drops itself | data: the original's files in 26.4.1's format | `data/*/loot_table` | played:0342a42 twin run, the same as Java: every block | done |
| B14 | Coal burns 144,000 ticks and blaze rods 24,000, nine times more each step while the number fits, up to five steps. No other compressed block burns | data: the original's fuel list | `cooking_fuel`, `context_int_provider` | played:0342a42 twin run, the same as Java: burned in a furnace, blast furnace and smoker | done |
| B15 | 720 blocks made of eleven other mods' blocks exist without those mods too: plain metal-like blocks, in no tab and no recipe. With the mod they take after its block | observed: original source; played in the original | `names.rs` (`WAITING`), `horizon/block` | rule:every_block_has_every_file played:0342a42 twin run of 0.4, the same as Java: every block, other mods' parts 1 to 4, and 12 more situations with them | done |
| B22 | The recipes, looks and properties those blocks get from their mods, and Powah's energizing recipes | observed: original source | none until those mods are in the pack | | blocked |
| B16 | Obsidian can't be pushed, no mob spawns on honey and blue ice sounds like the 26.4.1 one, as the plain blocks do in 26.4.1 | vanilla: `tools/block-facts` in both versions | `horizon/block` |  | adapted |
| B17 | The tooltip's number is written the way the computer's own language and country do it, not the game's: 6.561 in Germany | observed: original source (`NumberFormat.getInstance`) | `computer.rs`, `numbers.rs` | rule:counts_as_java_writes_them_there played:0342a42 the real game with 0.4, December 27: 387,420,489 and, on a computer set to German with the game in English, 387.420.489 | done |
| B18 | Every fireproof mob comes to magma, also those of other mods | vanilla: `fireImmune` | mixin `who` | rule:only_fireproof_mobs_spawn_on_magma played:0342a42 `tools/compressed-blocks/fireproof.py`: a made-up fireproof mob comes and a made-up normal one doesn't | done |
| B19 | A picture maker that lays one texture over another, for resource packs. The original's own pictures don't use it | observed: original source | `stacking.rs`, mixin `said` | rule:stacks_pictures_as_the_original_does played:0342a42 the real game with 0.4, December 27: a resource pack with a trapdoor over a diamond block and glass over gold showed both; one with a missing picture gave the original's warning in the log | done |
| B21 | A resource pack's entry for it that is written wrong, such as one without `base`: only that entry is left out. In Java the pack's whole list of pictures is | observed: original source (a `MapCodec` inside the atlas file); Horizon puts all packs' lists together first and hands each entry over by itself (`horizon-client-render/src/packs.rs`), and a mod can't change that part (E_MIXIN_NOT_REPLACEABLE) | `register_sprite_sources` | | adapted |
| B20 | Looks and translations | data: files identical to the original's, but for the magma's glow | `assets` | played:0342a42 steps 2, 4, 5 and 8 of TESTING.md, in 5.0.1-horizon.1 | done |

## Known in Horizon itself

Armour stands pushed over soul sand or honey aren't slowed, plain or compressed. In Java they are. Found by the twin run;
pigs and boats are slowed as in Java. The independent check found three more, on plain and compressed blocks alike:
experience orbs aren't slowed on soul sand, zombies in Soul Speed boots don't speed up there, and a red mushroom in full
light stays when the block beside it changes, where Java's pops off.

## Libraries

| Library | What this mod uses from it | Decision and reason |
|---|---|---|
| png | Reads the pictures a resource pack wants stacked | From the Rust registry: Horizon hands a mod only the file |
| serde_json | Reads whether a picture moves (`.mcmeta`) | From the Rust registry |

## API gaps

| Rows | What is missing | Counterpart in NeoForge or Fabric | Request |
|---|---|---|---|
| B8, B18 | A spawn rule a block brings itself, and whether an entity type is fireproof: two mixins do it. Traders, cats and raids look for a place without asking any mod | `isValidSpawn`, `EntityType.fireImmune` | not asked |
| B19 | A mod can't write in the game's log | `LogUtils` | not asked |

## Speed and threads

- The mod keeps one list, the ids of the compressed magma blocks. It is written once while the game starts and only read
  after that, so every region can use it at the same time.
- `mob_spawn_placement_check` is one of the hooks that would keep natural spawning on one thread
  (`docs/parallel-natural-spawning.md`). Horizon's published builds don't have that multi-threaded spawning yet: its
  switch, `upstream-parallel-mobs`, is off. **Look again at every new Horizon build.** If it's on, replace the hook.

Measured in the independent check: 1,200 pigs or 2,400 sliding items cost no more on compressed blocks than on plain ones,
and less than in Java. 622,080 blocks of all kinds at once: 0.5 ms a tick.

## Debt

| What | What goes wrong if nobody returns to it |
|---|---|
| `mob_spawn_placement_check`, above | Natural spawning stays on one thread once Horizon can use several |
| The mixins fit one Horizon build only | The build must be kept, or the mixins checked again on the next one |
| B22 | When one of the eleven mods joins the pack, its compressed blocks stay plain until the generator ran with it |
