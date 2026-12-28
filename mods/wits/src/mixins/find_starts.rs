fn find_starts(
    game: &Game<'_>,
    level: LevelRef,
    pos: [i32; 3],
) -> ::core::ops::ControlFlow<Option<Vec<mod_api::StructureAt>>> {
    use super::levels::wits::{Ground, names_at};
    use ::core::ops::ControlFlow::{Break, Continue};
    if !::mod_wits::search::asking() {
        return Continue(());
    }
    let Some(world) = game.native_level_world(level) else {
        return Break(None);
    };
    let (terrain, save) = if level.dimension() == game.dim.key() {
        (game.end.locator(), Some(&game.save))
    } else {
        let id = level.dimension_id();
        (game.levels.parked_locator_of(id), game.levels.parked_save_of(id))
    };
    let ground = Ground {
        dimension: level.dimension_id(),
        chunks: Some(&world.chunks),
        alias: world.chunks.alias(),
        terrain: terrain.as_deref(),
        save: save.map(|save| &**save),
    };
    ::mod_wits::search::answer(names_at(game, &ground, pos));
    Break(Some(Vec::new()))
}
