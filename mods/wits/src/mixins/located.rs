fn located(game: &Game<'_>, message: &Text) {
    use ::mod_wits::search::located_chunk;
    if message.translation_key() != Some("commands.locate.structure.success") {
        return;
    }
    if let Some((x, z)) = located_chunk(&message.component().to_string()) {
        super::levels::wits::found(game, (x, z));
    }
}
