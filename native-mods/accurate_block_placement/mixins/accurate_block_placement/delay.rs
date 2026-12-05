// remote::RemoteInputWorld::use_delay RETURN (pinned): the held Use's timer, 0 when the view
// came to a new spot for the block in hand.
fn accurate_block_placement_delay(world: &RemoteInputWorld<'_, '_>, value: u32) -> u32 {
    crate::game::accurate_block_placement_glue::use_delay(&*world.0, value)
}
