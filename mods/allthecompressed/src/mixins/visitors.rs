fn visitors(game: &Game<'_>, entity: &str, pos: [i32; 3]) -> ::core::ops::ControlFlow<bool> {
    let below = game.block_name([pos[0], pos[1] - 1, pos[2]]);
    if !::mod_allthecompressed::is_hot(&below) {
        return ::core::ops::ControlFlow::Continue(());
    }
    if game.res.mob_types().get(entity).is_some_and(|kind| kind.flags.fire_immune) {
        return ::core::ops::ControlFlow::Continue(());
    }
    ::core::ops::ControlFlow::Break(false)
}
