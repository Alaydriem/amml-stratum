// Which colours the ghost border uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GhostBorderPalette {
    // Sky blue and orange, for dark scenes.
    #[default]
    Light,
    // Blue and vermillion, for bright scenes.
    Dark,
    // The two colour fields of the config.
    Custom,
}

// An unknown name keeps the default, so one bad value does not fail the whole config.
impl<'de> serde::Deserialize<'de> for GhostBorderPalette {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Ok(match name.as_str() {
            "dark" => Self::Dark,
            "custom" => Self::Custom,
            _ => Self::Light,
        })
    }
}
