/// A world loaded: the stored physics water colour applies there on the next
/// frame (`native_biome_colors` asks for it, then the terrain rebuilds).
fn physics_level_load(game: &mut crate::game::Game<'_>, dimension: &str) {
    let _ = (game, dimension);
    crate::game::physics_glue::level_load(game, dimension);
}
