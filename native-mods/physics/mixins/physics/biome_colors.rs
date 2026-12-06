/// The physics water colour, asked for every biome: the mesher reads it at
/// mesh time, and `refresh_biome_colors` rebuilds the terrain to apply it.
fn physics_biome_colors(
    game: &crate::game::Game<'_>,
    biome: &str,
    colors: &mut horizon_client::biome::BiomeColors,
) {
    let _ = biome;
    crate::game::physics_glue::biome_colors(game, colors);
}
