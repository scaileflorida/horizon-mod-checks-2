// Opens the station with its inputs, and then puts the one stack more in its result slot.
fn result(
    game: &mut Game<'_>,
    player: PlayerRef,
    menu: MenuKey,
    inputs: &[Option<ItemStack>],
    keep: &[ItemKey],
) -> ::core::ops::ControlFlow<Result<Option<i32>, OpenStationError>> {
    let slots = match portable(&game.menu_key_id(menu)) {
        Some(Portable::Table) => 9,
        Some(Portable::Station(kind)) => super::lan_stations::menu_of(kind).map_or(0, |(.., inputs)| inputs.len()),
        None => return ::core::ops::ControlFlow::Continue(()),
    };
    let Some((result, inputs)) = inputs.split_last().filter(|(_, inputs)| inputs.len() == slots) else {
        return ::core::ops::ControlFlow::Continue(());
    };
    let opened = game.player_open_station(player, menu, inputs.to_vec(), keep.to_vec());
    let conn = game.native_conn(player.uuid());
    let guest = game.lan.as_ref().and_then(|host| host.hub.guests.iter().position(|guest| Some(guest.conn) == conn));
    if let (Ok(Some(_)), Some(conn), Some(guest)) = (&opened, conn, guest)
        && let Some(menus) = game.lan.as_mut().and_then(|host| host.menus.get_mut(&conn))
    {
        // Out of the player's menus while it is filled, as the game does it.
        let (table, station) = (menus.crafting.table.take(), menus.station.take());
        if let Some(mut table) = table {
            game.guest_menu_op(guest, &mut table.2, |menu, env| menu.set_slot(env, 0, result.clone()));
            if let Some(menus) = game.lan.as_mut().and_then(|host| host.menus.get_mut(&conn)) {
                *menus.crafting.table = Some(table);
            }
            game.lan_send_table_content(conn);
        } else if let Some(mut station) = station {
            game.guest_menu_op(guest, &mut station.menu, |menu, env| menu.set_slot(env, slots, result.clone()));
            if let Some(menus) = game.lan.as_mut().and_then(|host| host.menus.get_mut(&conn)) {
                *menus.station = Some(station);
            }
            game.lan_send_station(conn);
        }
    }
    ::core::ops::ControlFlow::Break(opened)
}
