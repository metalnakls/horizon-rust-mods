use mod_api::{Tag, Text};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoodValue {
    /// Food points the item restores, `nutrition` in `minecraft:food`.
    pub nutrition: i32,
    /// Saturation points the item restores, `saturation` in the component.
    /// Newer Minecraft data packs this as the final value (a steak is 12.8),
    /// not the old 0.8-style multiplier.
    pub saturation: f32,
}

/// `minecraft:food` as the item report gives it: a compound of `nutrition` and `saturation`.
pub fn parse_food(tag: &Tag) -> Option<FoodValue> {
    if !matches!(tag, Tag::Compound(_)) {
        return None;
    }
    let nutrition = match tag.get("nutrition") {
        Some(Tag::Int(value)) => *value,
        Some(Tag::Byte(value)) => i32::from(*value),
        Some(Tag::Short(value)) => i32::from(*value),
        _ => return None,
    };
    // Newer Minecraft writes saturation as the final points gained (steak 12.8).
    let saturation = match tag.get("saturation") {
        Some(Tag::Float(bits)) => f32::from_bits(*bits),
        Some(Tag::Double(bits)) => f64::from_bits(*bits) as f32,
        _ => 0.0,
    };
    Some(FoodValue {
        nutrition,
        saturation,
    })
}

pub fn tooltip_lines(value: FoodValue) -> Vec<(Text, u32)> {
    let mut lines = Vec::new();
    if value.nutrition > 0 {
        lines.push((
            Text::translate(
                "appleskin.food",
                vec![Text::literal(value.nutrition.to_string())],
            ),
            0x55FF55,
        ));
    }
    if value.saturation > 0.0 {
        lines.push((
            Text::translate(
                "appleskin.saturation",
                vec![Text::literal(format!("{:.1}", value.saturation))],
            ),
            0xD9A21B,
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steak_tooltip_keeps_final_saturation_points() {
        let lines = tooltip_lines(FoodValue { nutrition: 8, saturation: 12.8 });
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].0, Text::translate("appleskin.food", vec![Text::literal("8")]));
        assert_eq!(lines[1].0, Text::translate("appleskin.saturation", vec![Text::literal("12.8")]));
    }

    #[test]
    fn low_saturation_is_an_absolute_gain() {
        let food = Tag::compound([
            ("nutrition", Tag::Int(2)),
            ("saturation", Tag::Float(0.8f32.to_bits())),
        ]);
        assert_eq!(parse_food(&food).unwrap().saturation, 0.8);
    }
}
