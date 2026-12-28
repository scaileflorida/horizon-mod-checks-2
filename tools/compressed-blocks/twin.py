#!/usr/bin/env python3
"""Writes the twin run's script for AllTheCompressed: twin.py > tools/twin/scripts/allthecompressed/twin.toml

A script and not a hand-written file, because every situation is played with every block.
Compressed obsidian isn't pushed here: Minecraft 26.4.1 itself made obsidian stay put, see PORT.md.
"""
import json
import re
from pathlib import Path

MOD = Path(__file__).resolve().parents[2] / "mods/allthecompressed"
ID = "allthecompressed"
def listed(what):
    text = re.search(what + r": &\[&str\] = &\[\n(.*?)\];", (MOD / "src/names.rs").read_text(), re.S)[1]
    return re.findall(r'"(\w+)"', text)


NAMES = listed("COMPRESSED")
# The blocks of mods that aren't there. The original makes them all the same.
WAITING = listed("WAITING")
OWN = ["flint_block", "blaze_rod_block", "antimatter_block"]
ONCE = [f"{n}_1x" for n in NAMES] + OWN
EVERY = [f"{n}_{t}x" for n in NAMES for t in range(1, 10)] + OWN
OTHERS = [f"{n}_1x" for n in WAITING]
EVERY_OTHER = [f"{n}_{t}x" for n in WAITING for t in range(1, 10)]
FUELS = [f"{n}_{t}x" for n in ["coal_block", "blaze_rod_block"] for t in range(1, 10)] + ["blaze_rod_block"]
cases = []
WORLDS = {f"flat_{n}": 0 for n in range(1, 7)}


def spots(things, step, low=-20, high=22):
    """A place for each thing, `step` apart, on ground where things move: further out they stand still."""
    row = range(low, high + 1, step)
    places = [(x, z) for z in row for x in row]
    assert len(places) >= len(things), (len(places), len(things))
    return list(zip(things, places))


def at(x, y, z):
    return " ".join("~" + (str(v) if v else "") for v in (x, y, z))


def case(name, do, watch, text, ticks=1, read=None, **more):
    # Each command waits for a tick, so the situations are shared out over servers that run side by side.
    world = min(WORLDS, key=WORLDS.get)
    WORLDS[world] += len(do) + sum(len(s["do"]) for s in more.get("step", [])) + len(watch) * (1 + len(read or range(ticks)))
    lines = ["[[case]]", f'world = "{world}"', f"name = {json.dumps(name)}", f"ticks = {ticks}", "alone = true"]
    if read:
        lines.append(f"read = {read}")
    for key, values in [("do", do), ("watch", watch), ("expect_text", text)]:
        lines += [f"{key} = [", *(f"  {json.dumps(v)}," for v in values), "]"]
    if "before" in more:
        lines.append(f"before = {json.dumps(more['before'])}")
    for step in more.get("step", []):
        lines += ["[[case.step]]", f"at = {step['at']}", f"do = {json.dumps(step['do'])}"]
    cases.append("\n".join(lines))


def shows(x, y, z, block):
    return f"command execute if block {at(x, y, z)} {block}"


# Every block exists, stays where it is put, and drops itself.
parts = [(f"part {n // 220 + 1}", EVERY[n:n + 220]) for n in range(0, len(EVERY), 220)]
parts += [(f"other mods' part {n // 220 + 1}", EVERY_OTHER[n:n + 220]) for n in range(0, len(EVERY_OTHER), 220)]
for part, blocks in parts:
    things = spots(blocks, 3)
    case(f"every block, {part}",
         [f"setblock {at(x, 5, z)} {ID}:{b}" for b, (x, z) in things],
         [shows(x, 5, z, f"{ID}:{b}") for b, (x, z) in things]
         + [f"command loot replace block {at(0, 0, 0)} container.0 mine {at(x, 5, z)} minecraft:stick" for _, (x, z) in things],
         ["Test passed"], before=["setblock ~ ~ ~ minecraft:barrel"])

# What the game's own tags say about each block, for tags both versions have.
tags = sorted(p.relative_to(MOD / "data/minecraft/tags/block").with_suffix("").as_posix()
              for p in (MOD / "data/minecraft/tags/block").rglob("*.json"))
new = {"blocks_dolphin_jump", "blocks_fluid_flow", "blocks_lava_fire_spread", "blocks_motion",
       "blocks_motion_in_heightmap", "blocks_motion_in_heightmap_no_leaves", "blocks_motion_no_leaves",
       "causes_suffocation", "entities_can_teleport_to", "ice_melts_when_destroyed_above"}
def alone(things, of):
    place = [f"setblock {at(x, 0, z)} {ID}:{b}" for b, (x, z) in things]
    case(f"what each block counts as{of}", place,
         [shows(x, 0, z, f"#minecraft:{t}") for t in tags if t not in new for _, (x, z) in things],
         ["Test passed", "Test failed"])

    # Redstone goes through a conductor: a torch below, a lamp on top.
    case(f"redstone goes through{of}", [c for b, (x, z) in things for c in (
             f"setblock {at(x, 0, z)} minecraft:redstone_torch",
             f"setblock {at(x, 1, z)} {ID}:{b}",
             f"setblock {at(x, 2, z)} minecraft:redstone_lamp")],
         [shows(x, 2, z, "minecraft:redstone_lamp[lit=true]") for _, (x, z) in things]
         + [shows(x, 1, z, f"{ID}:{b}") for b, (x, z) in things],
         ["Test passed", "Test failed"], ticks=6, read=[6])

    # A note block's instrument is the block's below it.
    instruments = ["harp", "basedrum", "snare", "hat", "bass", "flute", "bell", "guitar", "chime", "xylophone",
                   "iron_xylophone", "cow_bell", "didgeridoo", "bit", "banjo", "pling"]
    case(f"the note each block plays{of}", place + [f"setblock {at(x, 1, z)} minecraft:note_block" for _, (x, z) in things],
         [shows(x, 1, z, f"minecraft:note_block[instrument={i}]") for i in instruments for _, (x, z) in things],
         ["Test passed", "Test failed"], ticks=2, read=[2])

    # Something stuck in a block loses health, except in glass.
    case(f"stuck inside{of}", [c for b, (x, z) in things for c in (
             f"setblock {at(x, 0, z)} {ID}:{b}",
             f"summon pig {at(x, 0, z)} {{NoAI:1b,NoGravity:1b,Silent:1b,Tags:[\"p{x + 50}_{z + 50}\"]}}")],
         [f"command execute as @e[tag=p{x + 50}_{z + 50}] run data get entity @s Health" for _, (x, z) in things],
         ["entity data: 10.0f", "entity data: 4.0f"], ticks=60, read=[60])

    # Water on top stays on top, and runs down beside it.
    case(f"water runs around{of}", place + [f"setblock {at(x, 1, z)} minecraft:water" for _, (x, z) in things],
         [shows(x + a, y, z, b) for _, (x, z) in things for a, y, b in
          [(0, 1, "minecraft:water[level=0]"), (1, 1, "minecraft:water"), (1, 0, "minecraft:water"), (2, 0, "minecraft:water")]]
         + [shows(x, 0, z, f"{ID}:{b}") for b, (x, z) in things],
         ["Test passed", "Test failed"], ticks=40, read=[10, 20, 40])
    case(f"water does not run in{of}", [c for b, (x, z) in things for c in (
             f"fill {at(x, 0, z)} {at(x + 2, 1, z)} minecraft:barrier",
             f"setblock {at(x + 1, 0, z)} {ID}:{b}", f"setblock {at(x + 2, 0, z)} minecraft:air",
             f"setblock {at(x, 0, z)} minecraft:water")],
         [shows(x + 1, 0, z, f"{ID}:{b}") for b, (x, z) in things] + [shows(x + 2, 0, z, "minecraft:water") for _, (x, z) in things],
         ["Test passed", "Test failed"], ticks=40, read=[40])

    # A piston pushes it, and pulls it back.
    pushed = [t for t in things if t[0] != "obsidian_1x"]
    case(f"pushed by a piston{of}", [c for b, (x, z) in pushed for c in (
             f"setblock {at(x, 0, z)} minecraft:sticky_piston[facing=east]",
             f"setblock {at(x + 1, 0, z)} {ID}:{b}", f"setblock {at(x, 1, z)} minecraft:redstone_block")],
         [shows(x + a, 0, z, f"{ID}:{b}") for b, (x, z) in pushed for a in (1, 2)],
         ["Test passed", "Test failed"], ticks=20, read=[8, 20],
         step=[{"at": 9, "do": [f"setblock {at(x, 1, z)} minecraft:air" for _, (x, z) in pushed]}])


alone(spots(ONCE, 4), "")
alone(spots(OTHERS, 4), ", other mods' blocks")

# In a furnace: how long each burns, and that everything else doesn't.
for oven in ["furnace", "blast_furnace", "smoker"]:
    meat = "minecraft:raw_iron" if oven == "blast_furnace" else "minecraft:beef"
    fuel = spots([f for f in ONCE if f not in FUELS] + FUELS + OTHERS[:1] if oven == "furnace" else FUELS, 4)
    case(f"burned in a {oven}", [c for f, (x, z) in fuel for c in (
             f"setblock {at(x, 0, z)} minecraft:{oven}",
             f"item replace block {at(x, 0, z)} container.0 with {meat} 2",
             f"item replace block {at(x, 0, z)} container.1 with {ID}:{f}")],
         [shows(x, 0, z, f"minecraft:{oven}[lit=true]") for _, (x, z) in fuel]
         + [f"command data get block {at(x, 0, z)} {what}" for _, (x, z) in fuel
            for what in ("lit_time_remaining", "lit_total_time", "cooking_time_spent", "Items")],
         ["Test passed", "Test failed"], ticks=250, read=[2, 50, 101, 150, 201, 250])

# Nine become one, and one becomes nine, in a crafter.
for tier in (1, 2, 9):
    def packed(name, t):
        return f"{ID}:{name}_{t}x"
    for way in ("compress", "decompress"):
        crafts = spots(NAMES, 4)
        do = []
        for name, (x, z) in crafts:
            recipe = json.loads((MOD / f"data/{ID}/recipe/{way}/{name}_{tier}x.json").read_text())
            if way == "decompress":
                give, slots = packed(name, tier), 1
            elif tier > 1:
                give, slots = packed(name, tier - 1), 9
            else:
                give, slots = [v for v in recipe["key"].values()][0], 9
            do.append(f"setblock {at(x, 0, z)} minecraft:crafter[orientation=up_north]")
            do.append(f"setblock {at(x, 1, z)} minecraft:barrel")  # catches what is made, which would fly anywhere
            do += [f"item replace block {at(x, 0, z)} container.{i} with {give}" for i in range(slots)]
        case(f"{way} to {tier}" if way == "compress" else f"{way} from {tier}", do,
             [f"block {at(x, 1, z)}" for _, (x, z) in crafts] + [f"block {at(x, 0, z)}" for _, (x, z) in crafts],
             ["minecraft:" if way == "decompress" and tier == 1 else f"{ID}:"], ticks=12, read=[12],
             step=[{"at": 2, "do": [f"setblock {at(x + 1, 0, z)} minecraft:redstone_block" for _, (x, z) in crafts]}])

# Slow and plain ground, by how far a push carries things over it. The game's own blocks are beside them: where the two
# games differ on those too, it isn't the mod. Armour stands are left out for that: Horizon's own soul sand and honey
# don't slow them, and Java's do.
ground = [f"{ID}:{b}" for b in ["soul_sand_1x", "soul_sand_9x", "honey_block_1x", "honey_block_9x", "stone_1x",
                                "magma_block_1x", "glass_1x"]] + ["minecraft:soul_sand", "minecraft:stone"]
slides = [(b, 4 * i - 16) for i, b in enumerate(ground)]
for thing, more in [("pig", 'Silent:1b,attributes:[{id:"minecraft:movement_speed",base:0.0d}],'), ("oak_boat", "")]:
    case(f"{thing.replace('_', ' ')} sliding over it", [c for b, z in slides for c in (
             f"fill {at(-10, 0, z)} {at(10, 0, z)} {b}",
             f"summon {thing} {at(-9, 1, z)} {{{more}Tags:[\"s{z + 50}\"],Motion:[1.5d,0.0d,0.0d]}}")],
         [f"command execute as @e[tag=s{z + 50}] run data get entity @s {what}" for _, z in slides for what in ("Pos", "Motion")],
         ["entity data"], ticks=30)

def beside(things, of):
    place = [f"setblock {at(x, 0, z)} {ID}:{b}" for b, (x, z) in things]
    # A beacon counts them, fire on them burns blue, and they hang in the air.
    case(f"under a beacon{of}", [c for b, (x, z) in things for c in (
             f"fill {at(x - 1, 0, z - 1)} {at(x + 1, 0, z + 1)} {ID}:{b}", f"setblock {at(x, 1, z)} minecraft:beacon")],
         [f"command data get block {at(x, 1, z)} Levels" for _, (x, z) in things], ["block data: 1", "block data: 0"],
         ticks=100, read=[100])
    case(f"fire on top{of}", place + [f"setblock {at(x, 1, z)} minecraft:soul_fire" for _, (x, z) in things],
         [shows(x, 1, z, "minecraft:soul_fire") for _, (x, z) in things], ["Test passed", "Test failed"], ticks=3, read=[3])
    case(f"hanging in the air{of}", [f"setblock {at(x, 8, z)} {ID}:{b}" for b, (x, z) in things],
         [shows(x, 8, z, f"{ID}:{b}") for b, (x, z) in things], ["Test passed"], ticks=20, read=[20])

    # A dispenser drops it: it charges no respawn anchor, and a hopper finds nothing to compost.
    case(f"out of a dispenser{of}", [c for b, (x, z) in things for c in (
             f"setblock {at(x, 0, z)} minecraft:dispenser[facing=up]", f"setblock {at(x, 1, z)} minecraft:respawn_anchor",
             f"item replace block {at(x, 0, z)} container.0 with {ID}:{b}")],
         [shows(x, 1, z, "minecraft:respawn_anchor[charges=0]") for _, (x, z) in things] + [f"block {at(x, 0, z)}" for _, (x, z) in things],
         ["Test passed"], ticks=12, read=[12],
         step=[{"at": 2, "do": [f"setblock {at(x + 1, 0, z)} minecraft:redstone_block" for _, (x, z) in things]}])
    case(f"into a composter{of}", [c for b, (x, z) in things for c in (
             f"setblock {at(x, 0, z)} minecraft:composter", f"setblock {at(x, 1, z)} minecraft:hopper",
             f"item replace block {at(x, 1, z)} container.0 with {ID}:{b} 8")],
         [shows(x, 0, z, "minecraft:composter[level=0]") for _, (x, z) in things] + [f"block {at(x, 1, z)}" for _, (x, z) in things],
         ["Test passed"], ticks=30, read=[30])


beside(spots(ONCE, 4), "")
beside(spots(OTHERS, 4), ", other mods' blocks")

print(f'''# Written by tools/compressed-blocks/twin.py. Don't edit.
mod = "{ID}"
# Without the mod its blocks can't be placed at all.
plain = false
tolerance = 0.00001
''')
print("\n\n".join(f'[[world]]\nname = "{world}"' for world in WORLDS) + "\n")
print("\n\n".join(cases))
