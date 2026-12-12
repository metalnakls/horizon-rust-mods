mod bar;
mod food;
mod icons;
mod preview;
use mod_api::{
    ClientHost, ComponentId, GuiLayerPostEvent, Hooks, ItemResource, ItemTooltipEvent, Registrar,
    RegistrationContext, SettingSpec,
};
use std::cell::Cell;
#[derive(Clone, Copy, Debug)]
pub struct Hunger {
    pub food: i32,
    pub saturation: f32,
    pub exhaustion: f32,
    pub exhaustion_visible: bool,
    pub health: f32,
    pub held: Option<(u32, f32)>,
    pub held_regeneration: Option<(i32, i32)>,
    pub natural_regeneration: bool,
    pub peaceful: bool,
    pub regeneration_blocked: bool,
}

// The game sends the active window's data immediately before dispatching its HUD hook.
thread_local! { static HEALTH_ROW: Cell<Option<Hunger>> = const { Cell::new(None) }; }
pub fn set_health_row(row: Option<Hunger>) {
    HEALTH_ROW.set(row);
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for (key, label) in [
            ("enable_mod", "appleskin.setting.enable_mod"),
            ("show_saturation", "appleskin.setting.show_saturation"),
            ("exhaustion", "appleskin.setting.exhaustion"),
            ("preview", "appleskin.setting.preview"),
            ("show_tooltip", "appleskin.setting.show_tooltip"),
        ] {
            let _ = r.register_setting(SettingSpec::toggle(key, label, true));
        }
        let _ = r.register_setting(SettingSpec::choice(
            "animation",
            "appleskin.setting.animation",
            [
                "appleskin.setting.fade",
                "appleskin.setting.pulse",
                "appleskin.setting.both",
            ],
            2,
        ));
    }
    fn gui_layer_post(&self, host: &dyn ClientHost, event: &mut GuiLayerPostEvent<'_>) {
        if event.layer != "minecraft:player_health" {
            return;
        }
        if let Some(hunger) = HEALTH_ROW.take()
            && host.setting_bool("enable_mod").unwrap_or(true)
        {
            let options = preview::Options {
                saturation: host.setting_bool("show_saturation").unwrap_or(true),
                exhaustion: host.setting_bool("exhaustion").unwrap_or(true),
                preview: host.setting_bool("preview").unwrap_or(true),
                animation: match host.setting_choice("animation") {
                    Some(0) => preview::Animation::Fade,
                    Some(1) => preview::Animation::Pulse,
                    _ => preview::Animation::Both,
                },
            };
            bar::draw(event.draw, hunger, options);
        }
    }
    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        if !host.setting_bool("enable_mod").unwrap_or(true)
            || !host.setting_bool("show_tooltip").unwrap_or(true)
        {
            return;
        }
        // Read the *effective* component of the actual stack, not the item's
        // prototype default: a stack can override or remove `minecraft:food`,
        // and that is the value the player is actually looking at.
        let Some(food_id) = ComponentId::new("minecraft:food") else {
            return;
        };
        let resource = ItemResource::of(event.stack);
        let Some(tag) = resource.value(host, &food_id) else {
            return;
        };
        let Some(value) = food::parse_food(&tag) else {
            return;
        };
        for (mut text, rgb) in food::tooltip_lines(value) {
            text.style.color = Some(format!("#{:06X}", rgb & 0x00FF_FFFF));
            // Trailing u32 is RGBA: a bare 0xRRGGBB has alpha 0 and hides the
            // line. u32::MAX keeps the colour set on the Text above.
            event.lines.push((text, u32::MAX));
        }
    }
}
