use crate::structs::marker::Rotation;

// One built slot to draw this frame. The mesh is placed at `origin + turn(scale * (offset + position))`,
// where `position` is a vertex of the slot's mesh and `turn` turns around the vertical axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GhostDraw {
    pub slot: u32,
    // World position of the cell corner the slot's mesh is placed from.
    pub origin: [i32; 3],
    // Mesh cells from `origin` to the slot's first cell, before the scale. Zero for the full ghost.
    pub offset: [i32; 3],
    // Factor applied to the mesh positions about `origin`: 1.0 for the full ghost and the marker, below 1.0 for the
    // mini ghost.
    pub scale: f32,
    // The turn since the mesh was built: R0 for every mesh of the current build. A mesh of the build before a
    // rotation is drawn turned until the new meshes are ready.
    pub turn: Rotation,
}

impl GhostDraw {
    // The mini ghost, which stands beside the build at a smaller scale.
    pub fn is_miniature(&self) -> bool {
        self.scale < 1.0
    }

    // This draw after the build turned by `by` around the cell at `pivot`. `corner` and `size` are the lowest
    // corner and the size of the turned build; the mini ghost is placed beside that corner.
    pub fn turned(self, by: Rotation, pivot: [i32; 3], corner: [i32; 3], size: [u32; 3]) -> Self {
        let turn = self.turn.turned(by.quarters() as i8);
        if self.is_miniature() {
            let far = turn.turn_offset(turn.turn_size(size).map(i64::from));
            let back = turn.inverse().turn_offset([-far[0].max(0), 0, -far[2].max(0)]);
            return Self { origin: corner, offset: back.map(|value| value as i32), turn, ..self };
        }
        // The turn is around the middle of the pivot cell, so it is worked out in half cells.
        let middle = [0, 1, 2].map(|axis| 2 * i64::from(pivot[axis]) + 1);
        let from_middle = [0, 1, 2].map(|axis| 2 * i64::from(self.origin[axis]) - middle[axis]);
        let moved = by.turn_offset(from_middle);
        Self { origin: [0, 1, 2].map(|axis| ((moved[axis] + middle[axis]) / 2) as i32), turn, ..self }
    }
}
