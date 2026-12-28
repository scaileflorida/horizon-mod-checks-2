fn came_at_once(game: &Game<'_>) {
    let full = |x, z| game.tickets.loading_level(x, z) <= horizon_client::ticket_levels::FULL;
    ::mod_wits::kept::settle(&game.save.root, game.world.game_time, full);
}
