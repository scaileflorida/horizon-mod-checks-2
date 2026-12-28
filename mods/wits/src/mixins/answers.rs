fn answers(game: &mut Game<'_>, context: &Context) -> ::core::ops::ControlFlow<super::commands::R<i32>> {
    use crate::game::api_values::TryIntoEngine;
    use ::core::ops::ControlFlow::{Break, Continue};
    let source = game.command_source.unwrap_or_else(|| game.player_source());
    let player = source.entity.filter(|entity| entity.is_player());
    let (dimension, pos, spot) = match context.literals.first().map(String::as_str) {
        Some("wits") => {
            // Where the player stands, even when the command runs elsewhere.
            let pos = player.and_then(|player| game.target_position(player)).unwrap_or([0.0; 3]);
            (source.dimension, pos.map(|c| c.floor() as i32), None)
        }
        Some("witsop") => {
            let (Some(Arg::Resource(id)), Some(Arg::Coords(coords))) =
                (context.get("dimension"), context.get("location"))
            else {
                return Continue(());
            };
            let pos = game.resolve_coords(coords).map(|c| c.floor() as i32);
            if ::mod_wits::search::past_the_edge(pos, horizon_client::streaming::MAX_CHUNK_COORDINATE) {
                return Break(Err(horizon_client::command::CommandError::unexpected()));
            }
            if !Dim::exists(id) {
                return Continue(());
            }
            (Dim::from_id(id), pos, Some(pos))
        }
        _ => return Continue(()),
    };
    // The server's own game holds every dimension.
    if game.regions.link.is_none() || dimension == game.dim {
        return Continue(());
    }
    let Some(names) = super::levels::wits::elsewhere(game, dimension, pos) else {
        return Break(Err(super::commands::err("command.failed", &[])));
    };
    let Ok(line) = ::mod_wits::answer(&names, spot).try_into_engine(&()) else {
        return Break(Err(super::commands::err("command.failed", &[])));
    };
    // Answers to the console and command blocks also go to the operators.
    if player.is_some() {
        game.native_feedback(line);
    } else {
        game.native_feedback_broadcast(line);
    }
    Break(Ok(1))
}
