# Crafting on a Stick-H

Nine workbenches you can carry and use anywhere. A port of
[OfekN's mod](https://www.curseforge.com/minecraft/mc-mods/crafting-on-a-stick) to Horizon, for Minecraft 26.4.1, built on
[DrDth's Horizon port](https://github.com/DrDth/crafting-on-a-stick-horizon).

- Crafting table, loom, grindstone, cartography table, stonecutter, smithing table and the three anvils. Craft one from the
  block and a stick, and turn it back the same way.
- Use one to open it where you stand. It closes when you no longer carry it.
- The crafting table keeps its grid in the item.
- An anvil wears out as the block does: 12 in 100 uses turn it into the next anvil, and the last one breaks.
- **V** opens a stick you carry without holding it. Hold V for a wheel with all of them. Right-click changes the wheel into
  a row.

The H stands for Horizon. The original is "Crafting On A Stick" by OfekN.

It is a native mod for Horizon `nightly-2026-12-25-0342a42`. The server and every player need it.

## Settings

| File in `config/` | Setting | What it does |
| --- | --- | --- |
| `crafting_on_a_stick-common.toml` | `storeItems = true` | The crafting table keeps its grid |
| `crafting_on_a_stick-client.toml` | `wheelType = "round"` | `round` or `list` |

## Differences from the original

The codes match the rows in `PORT.md`.

- (B15) No Curios slot for the sticks. Curios isn't on Horizon.
- (B16) The recipe viewer doesn't list the sticks as places to craft.
- (B25) In Controls, the key is listed under the mod's name. In the original it is among the game's own keys, under
  Inventory.
- (B26) With `storeItems` written in quotes, such as `"false"`, the original loses what is in the grid when the crafting
  table closes. Here the word is read.
- (B27) With `[regions]` on, being teleported far away closes an open menu, as it does a chest. In the original it stays
  open.

`PORT.md` lists every behaviour and how it was checked. `MOD.md` says which versions it was made from.
