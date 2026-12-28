use crate::structs::ghost::{
    GhostBorderColours, GhostBorderLook, GhostBorderPalette, GhostBorderStyle, GhostBorderWidth,
};

// The `ghost` block of the config file.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct GhostConfig {
    // Draw distance in chunks. 0 follows the game's render distance.
    pub draw_distance: u32,
    // GPU memory the ghost meshes may hold, in MiB.
    pub mesh_budget_mb: u32,
    // Cells turned into mesh in one frame.
    pub cells_per_frame: u32,
    // Shows the full-detail mini ghost at the build's lowest corner in Whole view.
    pub miniature: bool,
    // Outlines the cells of the shown layer that still need a block.
    pub border: bool,
    // RGBA of the outline of a cell with no block, each channel 0 to 1. The alpha is ignored.
    pub border_empty_colour: [f32; 4],
    // RGBA of the outline and cross of a cell with the wrong block, each channel 0 to 1. The alpha is ignored.
    pub border_wrong_colour: [f32; 4],
    // Plain strips, or strips over a dark edge.
    pub border_style: GhostBorderStyle,
    // Width of each strip.
    pub border_width: GhostBorderWidth,
    // The colours of the strips. Custom takes the two colour fields.
    pub border_palette: GhostBorderPalette,
}

impl GhostConfig {
    pub const DEFAULT_CELLS_PER_FRAME: u32 = 600;

    // The smallest mesh budget: 1 MiB.
    pub const MIN_BUDGET_BYTES: u64 = 1024 * 1024;
    // The smallest frame allowance; the scheduler still hands out one job per frame below it.
    pub const MIN_CELLS_PER_FRAME: u32 = 64;
    // The alpha byte of every border colour. The alpha channel of the config colours is ignored.
    pub const BORDER_ALPHA: u8 = 255;
    // Okabe-Ito sky blue.
    pub const DEFAULT_EMPTY_COLOUR: [f32; 4] = [0.337, 0.706, 0.914, 1.0];
    // Okabe-Ito orange.
    pub const DEFAULT_WRONG_COLOUR: [f32; 4] = [0.902, 0.624, 0.0, 1.0];
    // Okabe-Ito blue.
    pub const DARK_EMPTY_COLOUR: [f32; 4] = [0.0, 0.447, 0.698, 1.0];
    // Okabe-Ito vermillion.
    pub const DARK_WRONG_COLOUR: [f32; 4] = [0.835, 0.369, 0.0, 1.0];

    pub fn mesh_budget_bytes(&self) -> u64 {
        u64::from(self.mesh_budget_mb).saturating_mul(1024 * 1024).max(Self::MIN_BUDGET_BYTES)
    }

    pub fn cells_per_frame(&self) -> u32 {
        self.cells_per_frame.max(Self::MIN_CELLS_PER_FRAME)
    }

    // The outline colours as bytes. A colour with a non-finite or out-of-range channel falls back to its default.
    // The palette picks them; Custom takes the two colour fields.
    pub fn border_colours(&self) -> GhostBorderColours {
        match self.border_palette {
            GhostBorderPalette::Light => GhostBorderColours {
                empty: Self::colour_bytes(Self::DEFAULT_EMPTY_COLOUR, Self::DEFAULT_EMPTY_COLOUR),
                wrong: Self::colour_bytes(Self::DEFAULT_WRONG_COLOUR, Self::DEFAULT_WRONG_COLOUR),
            },
            GhostBorderPalette::Dark => GhostBorderColours {
                empty: Self::colour_bytes(Self::DARK_EMPTY_COLOUR, Self::DARK_EMPTY_COLOUR),
                wrong: Self::colour_bytes(Self::DARK_WRONG_COLOUR, Self::DARK_WRONG_COLOUR),
            },
            GhostBorderPalette::Custom => GhostBorderColours {
                empty: Self::colour_bytes(self.border_empty_colour, Self::DEFAULT_EMPTY_COLOUR),
                wrong: Self::colour_bytes(self.border_wrong_colour, Self::DEFAULT_WRONG_COLOUR),
            },
        }
    }

    // Colours, width and style of the border.
    pub fn border_look(&self) -> GhostBorderLook {
        GhostBorderLook {
            colours: self.border_colours(),
            width: self.border_width,
            outlined: self.border_style == GhostBorderStyle::Outlined,
        }
    }

    fn colour_bytes(colour: [f32; 4], fallback: [f32; 4]) -> [u8; 4] {
        let valid = colour[..3].iter().all(|channel| channel.is_finite() && (0.0..=1.0).contains(channel));
        let chosen = if valid { colour } else { fallback };
        let [r, g, b, _] = chosen.map(|channel| (channel * 255.0).round() as u8);
        [r, g, b, Self::BORDER_ALPHA]
    }

    pub fn draw_distance_chunks(&self, game_render_distance: u32) -> u32 {
        if self.draw_distance == 0 { game_render_distance } else { self.draw_distance }
    }
}

impl Default for GhostConfig {
    fn default() -> Self {
        Self {
            draw_distance: 0,
            mesh_budget_mb: 1024,
            cells_per_frame: Self::DEFAULT_CELLS_PER_FRAME,
            miniature: true,
            border: false,
            border_empty_colour: Self::DEFAULT_EMPTY_COLOUR,
            border_wrong_colour: Self::DEFAULT_WRONG_COLOUR,
            border_style: GhostBorderStyle::Plain,
            border_width: GhostBorderWidth::Thin,
            border_palette: GhostBorderPalette::Light,
        }
    }
}
