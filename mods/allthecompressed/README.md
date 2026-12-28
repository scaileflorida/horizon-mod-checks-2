# AllTheCompressed-H

Compress nine blocks into one, up to nine times over, and turn them back without losing any. A port of
[Pdiddy973's mod](https://www.curseforge.com/minecraft/mc-mods/allthecompressed) to Horizon, for Minecraft 26.4.1.

- 95 blocks, each in nine sizes. The largest holds 387,420,489 blocks. The tooltip says how many are inside.
- A compressed block is as hard, as heavy to blow up and as bright as the block inside it, and sounds the same.
- Compressed coal and blaze rods burn nine times longer with each step, up to five steps.
- Three blocks of its own: flint, blaze rods, and antimatter, which has no recipe.
- They have their own creative tab.

The H stands for Horizon. The original is "AllTheCompressed" by Pdiddy973.

It is a native mod made for one Horizon build, `nightly-2026-12-25-0342a42`. It won't build on another one. The server and every player need it.

## Differences from the original

The codes match the rows in `PORT.md`.

- (B16) Pistons can't push compressed obsidian, no mob spawns on compressed honey, and compressed blue ice has sounds of its
  own instead of glass. Minecraft changed all three for the plain blocks between 26.1.2 and 26.4.1, and a compressed block
  follows its own block.
- (B21) When a resource pack uses the `allthecompressed:stacking` picture maker and one of its entries is written wrong, only
  that entry is left out. In the original it is the whole file.
- (B22) The original also compresses blocks of eleven other mods (AllTheModium, AllTheOres, AllTheTweaks, Applied
  Energistics 2, Applied Flux, ExtendedAE, Ender IO, Forbidden Arcanus, Powah, Productive Bees and XyCraft). None of them
  is in this pack yet, so those blocks are plain and can't be made, as in the original without these mods. Their recipes and
  looks are added with each mod, and Powah's way to make blaze and flint blocks with it.
- Armour stands slide over compressed soul sand and honey as if they were plain ground. Horizon's own soul sand does the
  same.

`PORT.md` lists every behaviour and how it was checked. `MOD.md` says which versions it was made from.
