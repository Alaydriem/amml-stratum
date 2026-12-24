// The corner of the screen the HUD card is drawn in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HudCorner {
    #[default]
    BottomRight,
    BottomLeft,
    TopLeft,
}

// An unknown name keeps the default, so one bad value does not fail the whole config.
impl<'de> serde::Deserialize<'de> for HudCorner {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Ok(match name.as_str() {
            "bottom_left" => Self::BottomLeft,
            "top_left" => Self::TopLeft,
            _ => Self::BottomRight,
        })
    }
}
