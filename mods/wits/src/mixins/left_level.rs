fn left_level(game: &Game<'_>) {
    wits::remember(&game.world_root, game.dim, &game.save, game.end.locator());
}
