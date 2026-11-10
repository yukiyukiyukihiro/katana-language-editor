use super::TextTabGroup;
use serde::Deserialize;

#[derive(Deserialize)]
struct WireGroup {
    id: String,
    name: String,
    #[serde(default)]
    color_hex: Option<String>,
    #[serde(default)]
    color: Option<String>,
    #[serde(default)]
    collapsed: bool,
    members: Vec<String>,
}

impl<'de> Deserialize<'de> for TextTabGroup {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        WireGroup::deserialize(deserializer).map(TextTabGroup::from)
    }
}

impl From<WireGroup> for TextTabGroup {
    fn from(wire: WireGroup) -> Self {
        let color_hex = match wire.color.as_deref().and_then(legacy_color) {
            Some(color) => color.to_owned(),
            None => match wire.color_hex {
                Some(color) => color,
                None => "#4A90D9".to_owned(),
            },
        };
        Self {
            id: wire.id,
            name: wire.name,
            color_hex,
            collapsed: wire.collapsed,
            members: wire.members,
        }
    }
}

fn legacy_color(color: &str) -> Option<&'static str> {
    match color {
        "Blue" => Some("#4A90D9"),
        "Red" => Some("#D94A4A"),
        "Green" => Some("#4AD97A"),
        "Yellow" => Some("#D9A04A"),
        "Purple" => Some("#9B59B6"),
        "Gold" => Some("#F1C40F"),
        "Teal" => Some("#1ABC9C"),
        "Grey" | "Gray" => Some("#95A5A6"),
        _ => None,
    }
}
