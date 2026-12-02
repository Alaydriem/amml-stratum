// How the ghost border strips are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GhostBorderStyle {
    // The coloured strip alone.
    #[default]
    Plain,
    // The coloured strip over a wider dark strip.
    Outlined,
}

// An unknown name keeps the default, so one bad value does not fail the whole config.
impl<'de> serde::Deserialize<'de> for GhostBorderStyle {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Ok(match name.as_str() {
            "outlined" => Self::Outlined,
            _ => Self::Plain,
        })
    }
}
