use super::Game;
use mod_appleskin::Hunger;
pub(super) fn appleskin_hunger(game: &Game<'_>) -> Option<Hunger> {
    let p = game.player.as_ref()?;
    let food = &p.health.food;
    if game.creative
        || game.spectator()
        || game.screen != super::Screen::Playing
        || game.title.is_some()
        || game.sign_edit.is_some()
        || game.book.is_some()
    {
        return None;
    }
    let held = game.held().and_then(|stack| {
        let info = game.items().get(&stack.item)?;
        horizon_client::item_sync::food(stack, info.food)
    });
    let held_regeneration = game
        .held()
        .and_then(|stack| game.consumable(stack))
        .and_then(|consumable| {
            consumable.effects.iter().find_map(|effect| match effect {
                horizon_client::items::ConsumeEffect::ApplyEffects { effects, .. } => effects
                    .iter()
                    .find(|e| {
                        horizon_client::brewing::effect(&e.id)
                            .is_some_and(|d| d.id == "regeneration")
                    })
                    .map(|e| (e.duration, e.amplifier)),
                _ => None,
            })
        });
    let rules = game.world.health_rules;
    let active = &game.potions.effects;
    Some(Hunger {
        food: food.food,
        saturation: food.saturation,
        exhaustion: food.exhaustion,
        exhaustion_visible: game.remote.is_none(),
        health: p.health.health(),
        held,
        held_regeneration,
        natural_regeneration: rules.natural_regeneration,
        peaceful: rules.difficulty == horizon_world::food::Difficulty::Peaceful,
        regeneration_blocked: ["poison", "wither", "regeneration"]
            .iter()
            .any(|id| active.get(id).is_some()),
    })
}
