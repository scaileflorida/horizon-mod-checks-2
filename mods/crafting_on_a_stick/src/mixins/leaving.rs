fn leaving(trip: &HandOff) {
    if !trip.respawn && trip.arrival.dim != trip.from {
        ::mod_crafting_on_a_stick::left(trip.kit.guest.uuid);
    }
}
