/// Each frame: the physics frame-time auto-tune and a water colour waiting
/// for a world to apply in.
fn physics_frame(game: &mut crate::game::Game<'_>, elapsed: std::time::Duration) {
    crate::game::physics_glue::frame(game, elapsed);
}
