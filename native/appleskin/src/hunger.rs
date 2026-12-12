use super::Game;
use mod_appleskin::Hunger;
impl Game<'_> {
    pub(super) fn appleskin_hunger(&self) -> Option<Hunger> {
        let p = self.player.as_ref()?;
        let food = &p.health.food;
        if self.creative
            || self.spectator()
            || self.screen != super::Screen::Playing
            || self.title.is_some()
            || self.sign_edit.is_some()
            || self.book.is_some()
        {
            return None;
        }
        let held = self.held().and_then(|stack| {
            let info = self.items().get(&stack.item)?;
            horizon_client::item_sync::food(stack, info.food)
        });
        let held_regeneration = self
            .held()
            .and_then(|stack| self.consumable(stack))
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
        let rules = self.world.health_rules;
        let active = &self.potions.effects;
        Some(Hunger {
            food: food.food,
            saturation: food.saturation,
            exhaustion: food.exhaustion,
            exhaustion_visible: self.remote.is_none(),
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
}
