use crate::structs::hud::HudCorner;

// The `hud` block of the config file.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default)]
pub struct HudConfig {
    pub corner: HudCorner,
}
