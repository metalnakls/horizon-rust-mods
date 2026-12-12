fn snapshot(game: &crate::game::Game<'_>, layer: &str) {
    if layer == "minecraft:player_health" {
        mod_appleskin::set_health_row(crate::game::appleskin_hud::appleskin_hunger(game));
    }
}
