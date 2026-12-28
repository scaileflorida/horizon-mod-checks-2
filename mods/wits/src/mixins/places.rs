// Which structure starts hold a place, the way Java looks them up. It answers from the chunk in memory, else from its
// saved copy, else from the terrain generator, so it needs no chunk of its own and none that another region holds.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use horizon_client::chunk_map::ChunkMap;
use horizon_client::save::SaveDir;
use horizon_core::chunk_alias::LevelAlias;
use horizon_client::vanillagen::VanillaTerrain;

use super::super::{Dim, Game};

/// What is needed of a dimension to answer for it.
pub(in crate::game) struct Ground<'a> {
    pub dimension: &'a str,
    /// The chunks in memory. None for a dimension that isn't in this game.
    pub chunks: Option<&'a ChunkMap>,
    pub alias: &'a LevelAlias,
    /// None for a world without generated ground, which has no structures.
    pub terrain: Option<&'a VanillaTerrain>,
    pub save: Option<&'a SaveDir>,
}

/// A dimension this server has open.
struct Open {
    root: PathBuf,
    dim: Dim,
    save: Weak<SaveDir>,
    terrain: Weak<VanillaTerrain>,
}

static OPEN: Mutex<Vec<Open>> = Mutex::new(Vec::new());

pub(in crate::game) fn remember(root: &Path, dim: Dim, save: &Arc<SaveDir>, terrain: Option<Arc<VanillaTerrain>>) {
    let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
    let same = |level: &Open| level.dim == dim && level.root == root;
    if open.iter().any(|level| same(level) && level.save.as_ptr() == Arc::as_ptr(save)) {
        return;
    }
    open.retain(|level| level.save.strong_count() > 0 && !same(level));
    if let Some(terrain) = terrain {
        let (save, terrain) = (Arc::downgrade(save), Arc::downgrade(&terrain));
        open.push(Open { root: root.to_owned(), dim, save, terrain });
    }
}

/// The game found a start of a structure for someone, nobody having been there. Java makes and saves it then.
pub(in crate::game) fn found(game: &Game<'_>, chunk: (i32, i32)) {
    use ::mod_wits::kept::{asked_about, loaded};
    use ::mod_wits::search::REACH;
    let mut near = (-REACH..=REACH).flat_map(|dx| (-REACH..=REACH).map(move |dz| (chunk.0 + dx, chunk.1 + dz)));
    // Beside loaded ground Java has the start already, and keeps it.
    if !near.any(|at| game.world.chunks.contains_key(&at) || loaded(game.dim.id(), at).is_some()) {
        asked_about(&game.save.root, chunk, 0, game.world.game_time);
    }
}

/// With `[regions]` on a region holds only its own dimension. For another one it asks the terrain and the save that the
/// server has open, or opens them for this question. No chunk is made.
pub(in crate::game) fn elsewhere(game: &Game<'_>, dim: Dim, pos: [i32; 3]) -> Option<Vec<String>> {
    let find = || {
        let open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
        let level = open.iter().find(|level| level.dim == dim && level.root == *game.world_root)?;
        Some((level.save.upgrade()?, Some(level.terrain.upgrade()?)))
    };
    let (save, terrain) = match find() {
        Some(found) => found,
        None => match game.open_level(dim) {
            Ok(level) => (level.save, level.locator),
            Err(error) => {
                eprintln!("[wits] couldn't open {}: {error}", dim.id());
                return None;
            }
        },
    };
    let seed = game.runtime_terrain(dim).map_or(game.level.seed, |(_, seed)| seed);
    let alias = LevelAlias::new(super::super::chunk_alias::level_chunk_alias_for(dim.id(), seed));
    let ground = Ground { dimension: dim.id(), chunks: None, alias: &alias, terrain: terrain.as_deref(), save: Some(&save) };
    Some(names_at(game, &ground, pos))
}

pub(in crate::game) fn names_at(game: &Game<'_>, ground: &Ground<'_>, pos: [i32; 3]) -> Vec<String> {
    let &Ground { dimension, chunks, alias, save, .. } = ground;
    let Some(terrain) = ground.terrain else {
        return Vec::new();
    };
    // In a world that repeats, a start across the edge holds one of the place's other copies.
    let (x, z) = alias.block(pos[0], pos[2]);
    let mut places = vec![[x, pos[1], z]];
    alias.aliases_near(x >> 4, z >> 4, 8, |(cx, cz)| {
        places.push([x + (cx - (x >> 4)) * 16, pos[1], z + (cz - (z >> 4)) * 16]);
    });
    let chunk = (x >> 4, z >> 4);
    let refs = chunks.and_then(|chunks| chunks.get(&chunk)).map(|chunk| {
        let refs = chunk.structure_refs.iter();
        refs.map(|(id, start)| (id.to_string(), *start)).collect::<Vec<_>>()
    });
    // Not in memory here, but saved: its record says. Another region may hold the chunk, and what a
    // chunk refers to never changes once it is made.
    use horizon_core::nbt::Tag;
    let record = |x: i32, z: i32| save.and_then(|save| save.raw_chunk(x, z));
    let refs = refs.or_else(|| {
        let record = record(chunk.0, chunk.1)?;
        let status = match record.tag.get("Status")? {
            Tag::String(status) => status.to_string_lossy(),
            _ => return None,
        };
        // Put down before the references are looked for.
        if ["empty", "structure_starts"].contains(&status.trim_start_matches("minecraft:")) {
            return None;
        }
        let mut refs = Vec::new();
        if let Some(Tag::Compound(saved)) = record.tag.get("structures").and_then(|s| s.get("References")) {
            for (id, starts) in saved {
                if let Tag::LongArray(starts) = starts {
                    refs.extend(starts.iter().map(|&at| (id.to_string_lossy(), (at as i32, (at >> 32) as i32))));
                }
            }
        }
        Some(refs)
    });
    // A start answers with the box it was made with for as long as its chunk stays loaded, and with a smaller or moved one
    // once that chunk was saved and read back (`search::read_back`). A chunk made since it was loaded holds its starts itself.
    let own = |name: &str, x: i32, z: i32| {
        chunks.and_then(|chunks| chunks.get(&(x, z))).and_then(|chunk| chunk.structure_starts.iter().find(|start| *start.name == *name))
    };
    let folder = save.map(|save| save.root.clone()).unwrap_or_default();
    let now = game.world.game_time;
    let came_back = |name: &str, x: i32, z: i32| {
        use ::mod_wits::kept::{left, loaded};
        use ::mod_wits::search::REACH;
        if left(&folder, (x, z), now) {
            return true;
        }
        if chunks.is_some_and(|chunks| chunks.contains_key(&(x, z))) {
            return own(name, x, z).is_none();
        }
        // In another region's memory.
        if let Some(new) = loaded(dimension, (x, z)) {
            return !new;
        }
        if record(x, z).is_some() {
            return true;
        }
        // Nobody made that chunk. Java has its starts from when it made ground nearby.
        let near = || (-REACH..=REACH).flat_map(|dx| (-REACH..=REACH).map(move |dz| (x + dx, z + dz)));
        let own = |at| Some(chunks?.get(&at)?.generated);
        let mut held = near().filter_map(|at| own(at).or_else(|| loaded(dimension, at))).peekable();
        if held.peek().is_some() {
            return held.any(|new| !new);
        }
        near().any(|(x, z)| record(x, z).is_some())
    };
    let holds = |start: &horizon_world::worldgen::structure::start::StructureStart| {
        use horizon_world::worldgen::structure::start::Piece;
        // Going to disk never moves a box sideways.
        let (low, high) = (start.bounding_box.min, start.bounding_box.max);
        let above = |place: &[i32; 3]| [0, 2].iter().all(|&i| (low[i]..=high[i]).contains(&place[i]));
        if !places.iter().any(above) {
            return false;
        }
        let (x, z) = (start.chunk.x, start.chunk.z);
        // The generator may have read its own copy back already.
        let own = own(&start.name, x, z);
        let start = own.map_or(start, |own| &**own);
        if !came_back(&start.name, x, z) {
            return places.iter().any(|place| start.bounding_box.is_inside(*place));
        }
        // Read back before it was built. What settles on the ground since then moves its pieces, not this box.
        if own.is_some() && !start.pieces.iter().any(|piece| matches!(piece, Piece::Pool(_))) {
            return places.iter().any(|place| start.bounding_box.is_inside(*place));
        }
        let saved = if own.is_some() { None } else { record(x, z) };
        let children = saved.as_ref().and_then(|saved| {
            match saved.tag.get("structures")?.get("starts")?.get(&start.name)?.get("Children")? {
                Tag::List(children) if children.len() == start.pieces.len() => Some(children),
                _ => None,
            }
        });
        let boxes = start.pieces.iter().enumerate().map(|(i, piece)| match piece {
            // `PoolElementStructurePiece(.., CompoundTag)` works its box out again, without the height kept free above it.
            Piece::Pool(piece) => {
                let own = piece.element.bounding_box(piece.position, piece.rotation);
                [own.min, own.max]
            }
            Piece::Legacy(piece) => {
                let made = piece.bounding_box();
                // An igloo's pieces settle on the ground and forget it.
                let saved = children.filter(|_| piece.type_name() != "minecraft:iglu").and_then(|all| {
                    match all[i].get("BB")? {
                        Tag::IntArray(at) => <[i32; 6]>::try_from(&at[..]).ok(),
                        _ => None,
                    }
                });
                saved.map_or([made.min, made.max], |at| [[at[0], at[1], at[2]], [at[3], at[4], at[5]]])
            }
        });
        let made = [start.bounding_box.min, start.bounding_box.max];
        let pieces = [start.pieces_bounding_box.min, start.pieces_bounding_box.max];
        let back = ::mod_wits::search::read_back(made, pieces, boxes);
        places.iter().any(|place| (0..3).all(|i| (back[0][i]..=back[1][i]).contains(&place[i])))
    };
    let mut names = Vec::new();
    if let Some(refs) = refs {
        for (id, (x, z)) in refs {
            let starts = terrain.starts_at(x, z);
            let start = starts.iter().find(|start| *start.name == *id);
            names.extend(start.filter(|start| holds(start)).map(|_| id));
        }
    } else {
        // Nobody has made the chunk. Java makes it as far as its references: every start up to 8
        // chunks away whose box reaches into it. Its ground isn't needed.
        let mut around = ::std::collections::BTreeSet::new();
        for [x, _, z] in &places {
            around.extend((-8..=8).flat_map(|dx| (-8..=8).map(move |dz| ((x >> 4) + dx, (z >> 4) + dz))));
        }
        for (x, z) in around {
            let starts = terrain.starts_at(x, z);
            names.extend(starts.iter().filter(|start| holds(start)).map(|start| start.name.to_string()));
        }
        // Not saved yet, but another region has it.
        if ::mod_wits::kept::loaded(dimension, chunk).is_none() {
            ::mod_wits::kept::asked_about(&folder, chunk, 8, now);
        }
    }
    names
}
