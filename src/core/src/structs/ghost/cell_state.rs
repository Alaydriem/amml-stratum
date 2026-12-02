// What the world holds at one cell of a ghost layer, compared with the ghost block there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GhostCellState {
    // The cell is not part of the layer, or the world state is unknown.
    #[default]
    None,
    // The world block is the ghost block.
    Match,
    // The world holds no block where the ghost has one.
    Empty,
    // The world holds a different block than the ghost.
    Wrong,
}
