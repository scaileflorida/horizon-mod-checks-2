use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_owned()
}
fn ids(folder: &str) -> BTreeSet<String> {
    let files = std::fs::read_dir(root().join(folder)).unwrap();
    files
        .map(|f| {
            f.unwrap()
                .path()
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned()
        })
        .collect()
}
/// The ids of this mod a file names.
fn named(file: &str) -> BTreeSet<String> {
    let text = std::fs::read_to_string(root().join(file)).unwrap();
    text.split('"')
        .filter_map(|word| word.strip_prefix("allthecompressed:"))
        .map(str::to_owned)
        .collect()
}
fn blocks() -> BTreeSet<String> {
    let own = ["flint_block", "blaze_rod_block", "antimatter_block"].map(str::to_owned);
    let compressed = names::COMPRESSED
        .iter()
        .chain(names::WAITING)
        .flat_map(|name| (1..=TIERS).map(move |tier| format!("{name}_{tier}x")));
    compressed.chain(own).collect()
}

/// What Java's `NumberFormat.getInstance` made of the nine numbers, in places that write them differently.
#[test]
fn counts_as_java_writes_them_there() {
    let all = |place: &str| {
        let style = computer::style(place);
        (1..=9).map(|tier| quantity(tier, style)).collect::<Vec<_>>().join("|")
    };
    let english = "9|81|729|6,561|59,049|531,441|4,782,969|43,046,721|387,420,489";
    let german = "9|81|729|6.561|59.049|531.441|4.782.969|43.046.721|387.420.489";
    for place in ["", "en_US", "en", "ja_JP", "zh_Hans_CN", "hi_IN", "xx_YY", "pa_IN"] {
        assert_eq!(all(place), english, "{place}");
    }
    for place in ["de_DE", "de", "es_ES", "pt_BR", "it_IT", "tr_TR", "sr_Latn_RS", "en_DE"] {
        assert_eq!(all(place), german, "{place}");
    }
    assert_eq!(all("fr_FR"), german.replace('.', "\u{202f}"));
    assert_eq!(all("ru_RU"), german.replace('.', "\u{a0}"));
    assert_eq!(all("de_CH"), german.replace('.', "\u{2019}"));
    assert_eq!(all("ar_EG").split('|').last(), Some("٣٨٧٬٤٢٠٬٤٨٩"));
    assert!(all("uz_Arab_AF").ends_with("۳۸۷٬۴۲۰٬۴۸۹") && all("uz_UZ").ends_with("387\u{a0}420\u{a0}489"));
    assert!(numbers::STYLES.is_sorted_by_key(|(place, _)| place));
}

#[test]
fn only_fireproof_mobs_spawn_on_magma() {
    assert!(refuses(false, SpawnReason::Natural));
    assert!(refuses(false, SpawnReason::Patrol));
    assert!(!refuses(true, SpawnReason::Natural));
    assert!(!refuses(true, SpawnReason::ChunkGeneration));
    // A spawner's mobs don't look at the ground.
    assert!(!refuses(false, SpawnReason::Spawner));
    assert!(!refuses(false, SpawnReason::TrialSpawner));
}

/// A resource pack's entry of the picture maker: what it lays over what, and what it says when it can't.
#[test]
fn stacks_pictures_as_the_original_does() {
    use mod_api::Tag;
    use mod_api::{Identifier, ResourceReader, SpriteSourceOutput};
    use stacking::{Trouble, sprite};
    struct Pack(BTreeMap<String, Vec<u8>>);
    impl ResourceReader for Pack {
        fn read(&self, id: &Identifier) -> Option<Vec<u8>> {
            self.0.get(&id.to_string()).cloned()
        }
        fn read_stack(&self, _: &Identifier) -> Vec<Vec<u8>> {
            Vec::new()
        }
        fn list(&self, _: &str, _: &str) -> Vec<Identifier> {
            Vec::new()
        }
    }
    let picture = |width: u32, pixels: &[u8]| {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, width, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.write_header().unwrap().write_image_data(pixels).unwrap();
        out
    };
    let below = [10, 20, 30, 255, 10, 20, 30, 255, 10, 20, 30, 255, 1, 2, 3, 0];
    let above = [200, 0, 0, 255, 0, 0, 0, 0, 200, 100, 50, 128, 200, 100, 50, 7];
    let mut pack = Pack(BTreeMap::from([
        ("a:textures/block/below.png".into(), picture(4, &below)),
        ("a:textures/block/above.png".into(), picture(4, &above)),
        ("a:textures/block/small.png".into(), picture(1, &above[..4])),
    ]));
    let entry = |base: &str, overlay: &str| {
        let words = [("base", base), ("overlay", overlay), ("sprite", "a:block/made")];
        Tag::Compound(words.map(|(k, v)| (k.into(), Tag::String(v.into()))).into())
    };
    let made = sprite(&entry("a:block/below", "a:block/above"), &pack).unwrap();
    let SpriteSourceOutput::Pixels { sprite: name, width: 4, height: 1, rgba } = made else {
        panic!("{made:?}")
    };
    assert_eq!(name.to_string(), "a:block/made");
    // (200 * 128 + 10 * 127) / 255 and so on, as `ARGB.alphaBlend` counts it.
    assert_eq!(rgba, [200, 0, 0, 255, 10, 20, 30, 255, 105, 60, 40, 255, 200, 100, 50, 7]);
    let says = |pack: &Pack, base: &str, overlay: &str| sprite(&entry(base, overlay), pack).unwrap_err();
    assert_eq!(
        says(&pack, "a:block/none", "a:block/above"),
        Trouble::Warning("Missing base source texture: a:textures/block/none.png".into())
    );
    assert_eq!(
        says(&pack, "a:block/below", "a:block/none"),
        Trouble::Warning("Missing overlay source texture: a:textures/block/none.png".into())
    );
    assert!(matches!(says(&pack, "a:block/below", "a:block/small"), Trouble::Error(why) if why.contains("mismatched")));
    pack.0.insert("a:textures/block/above.png.mcmeta".into(), br#"{"animation":{}}"#.to_vec());
    assert!(matches!(says(&pack, "a:block/below", "a:block/above"), Trouble::Error(why) if why.contains("animated")));
}

#[test]
fn only_compressed_magma_is_hot() {
    assert!(is_hot("allthecompressed:magma_block_1x") && is_hot("allthecompressed:magma_block_9x"));
    for other in ["minecraft:magma_block", "allthecompressed:stone_1x", "magma_block_1x", ""] {
        assert!(!is_hot(other));
    }
}

#[test]
fn every_block_has_every_file() {
    let all = blocks();
    assert_eq!(all.len(), 1578);
    for folder in [
        "data/allthecompressed/horizon/block",
        "data/allthecompressed/loot_table/blocks",
        "assets/allthecompressed/blockstates",
        "assets/allthecompressed/models/block",
        "assets/allthecompressed/items",
    ] {
        let mut files = ids(folder);
        // The model the compressed grass blocks have as parent.
        files.remove("grass_block");
        assert_eq!(files, all, "{folder}");
    }
    // The blocks of mods that aren't there are in no tab and no recipe.
    let waiting = |id: &String| names::WAITING.iter().any(|name| tiers(name).any(|tier| tier[ID.len() + 1..] == *id));
    let ours: BTreeSet<_> = all.iter().filter(|id| !waiting(id)).cloned().collect();
    assert_eq!(ours.len(), 858);
    assert_eq!(
        named("data/allthecompressed/horizon/creative_tab/creative_tab.json"),
        ours
    );
    let words =
        std::fs::read_to_string(root().join("assets/allthecompressed/lang/en_us.json")).unwrap();
    for id in &all {
        assert!(
            words.contains(&format!("\"block.allthecompressed.{id}\"")),
            "{id} has no name"
        );
    }
    // The original has no recipe for antimatter.
    let mut crafted = ours;
    crafted.remove("antimatter_block");
    for way in ["compress", "decompress"] {
        assert_eq!(ids(&format!("data/allthecompressed/recipe/{way}")), crafted);
        let folder = format!("data/allthecompressed/advancement/recipes/building_blocks/{way}");
        assert_eq!(ids(&folder), crafted);
    }
}

/// Minecraft 26.4.1 asks tags whether a block is solid: water runs through one they leave out.
#[test]
fn every_block_is_solid() {
    let all = blocks();
    let solid = [
        "blocks_dolphin_jump",
        "blocks_fluid_flow",
        "blocks_lava_fire_spread",
        "blocks_motion",
        "blocks_motion_in_heightmap",
        "blocks_motion_in_heightmap_no_leaves",
        "blocks_motion_no_leaves",
        "entities_can_teleport_to",
        "ice_melts_when_destroyed_above",
    ];
    for tag in solid {
        assert_eq!(
            named(&format!("data/minecraft/tags/block/{tag}.json")),
            all,
            "{tag}"
        );
    }
    // The game says everything in `blocks_motion` suffocates, so glass is taken out again.
    let file = "data/minecraft/tags/block/causes_suffocation.json";
    let text = std::fs::read_to_string(root().join(file)).unwrap();
    assert!(text.contains("\"values\": [],"));
    let glass = (1..=9).map(|tier| format!("glass_{tier}x"));
    assert_eq!(named(file), glass.collect());
}

/// Every tag, recipe and tab entry names a block that exists.
#[test]
fn nothing_names_a_missing_block() {
    let all = blocks();
    let mut folders = vec![root().join("data")];
    let mut seen = BTreeMap::new();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let file = path
                .strip_prefix(root())
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            for id in named(&file) {
                if !id.contains('/') && !all.contains(&id) {
                    seen.insert(id, file.clone());
                }
            }
        }
    }
    assert_eq!(seen, BTreeMap::new());
}
