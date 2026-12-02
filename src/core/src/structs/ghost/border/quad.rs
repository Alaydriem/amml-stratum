// One quad of the ghost border, in the padded grid space of the block mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GhostBorderQuad {
    pub corners: [[f32; 3]; 4],
    pub rgba: [u8; 4],
}
