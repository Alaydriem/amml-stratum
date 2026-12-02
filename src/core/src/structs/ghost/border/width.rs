// How wide each ghost border strip is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GhostBorderWidth {
    #[default]
    Thin,
    Medium,
    Thick,
}

impl GhostBorderWidth {
    // The strip width in blocks.
    pub fn blocks(self) -> f32 {
        match self {
            Self::Thin => 1.0 / 32.0,
            Self::Medium => 2.0 / 32.0,
            Self::Thick => 3.0 / 32.0,
        }
    }

    // The width of the dark strip under an outlined strip: it starts at the same edge and runs one and a half times as far.
    pub fn rim_blocks(self) -> f32 {
        self.blocks() * 1.5
    }
}

// An unknown name keeps the default, so one bad value does not fail the whole config.
impl<'de> serde::Deserialize<'de> for GhostBorderWidth {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Ok(match name.as_str() {
            "medium" => Self::Medium,
            "thick" => Self::Thick,
            _ => Self::Thin,
        })
    }
}
