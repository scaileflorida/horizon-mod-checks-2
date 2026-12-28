fn who(game: &Game<'_>, call: &mod_api::__private::MobSpawnPlacementCheckCall<'_>) {
    let fireproof = game.res.mob_types().get(call.kind).is_some_and(|kind| kind.flags.fire_immune);
    ::mod_allthecompressed::asked_about(fireproof);
}
