fn open_dimension(game: &mut Game<'_>, context: &Context) {
    if context.literals.first().map(String::as_str) != Some("witsop") {
        return;
    }
    let Some(Arg::Resource(id)) = context.get("dimension") else {
        return;
    };
    if game.level(id).is_some() || !Dim::exists(id) {
        return;
    }
    // The way `execute in` opens it. It closes again by itself when nobody uses it.
    if let Some(back) = game.enter_command_level(Dim::from_id(id))
        && let Err(error) = game.enter_level(back)
    {
        eprintln!("[wits] couldn't go back to {}: {error}", back.id());
    }
}
