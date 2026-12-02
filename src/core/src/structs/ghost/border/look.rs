use super::{GhostBorderColours, GhostBorderWidth};

// Everything that sets how the ghost border looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GhostBorderLook {
    pub colours: GhostBorderColours,
    pub width: GhostBorderWidth,
    pub outlined: bool,
}
