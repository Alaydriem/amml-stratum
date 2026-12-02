// The outline colours of the ghost border as RGBA bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GhostBorderColours {
    pub empty: [u8; 4],
    pub wrong: [u8; 4],
}
