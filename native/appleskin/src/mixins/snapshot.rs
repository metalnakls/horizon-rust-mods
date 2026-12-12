fn snapshot(game: &crate::game::Game<'_>, layer: &str) {
    if layer == "minecraft:player_health" {
        mod_appleskin::set_health_row(game.appleskin_hunger());
    }
}
