fn sold_maps(game: &Game<'_>, made: &[(i32, [i32; 3], u8, String)]) {
    for (_, at, ..) in made {
        super::levels::wits::found(game, (at[0] >> 4, at[2] >> 4));
    }
}
