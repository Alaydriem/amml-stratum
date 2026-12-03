pub mod listing;
pub mod merge;

pub use listing::GhostBorderListing;
pub use merge::GhostBorderMerge;

use crate::structs::ghost::{GhostBorderLook, GhostBorderQuad, GhostCellState};

// Builds the outline quads of the cells of one ghost layer that still need a block: the twelve edges of each
// empty or wrong cell, and an X on the top face of each wrong cell.
//
// Each strip is one quad with one winding. Its front face looks away from the empty and wrong cells that touch its
// edge. When no side is away (the cells touch it evenly), a strip faces along the positive direction of its normal
// axis: up for a horizontal strip, the positive across axis for a vertical one. The front face is the side from
// which the corners run counter-clockwise. An X strip faces up.
//
// The output is in the padded grid space of the block mesh. Padded cell `(x, y, z)` spans `x..x + 1` on each axis.
pub struct GhostBorder {
    // Edge lattice of the padded grid: three axes of `(px + 1) * (py + 1) * (pz + 1)` nodes, X fastest, then Z,
    // then Y. 0 is no edge, 1 an empty cell edge, 2 a wrong cell edge. The larger value wins. The mesher bounds
    // the padded grid, so this holds at most 21 * 21 * 21 * 3 entries.
    edges: Vec<u8>,
}

impl GhostBorder {
    // The most quads one mesh holds.
    pub const MAX_QUADS: usize = 8191;
    // The most meshes one build fills.
    pub const MAX_MESHES: usize = 2;
    // Colour of the dark strip under an outlined strip; its alpha is the strip's.
    const RIM_RGB: [u8; 3] = [16, 16, 16];
    // How far a strip sits off the face it outlines, in cells.
    pub const INFLATE: f32 = 1.0 / 64.0;

    const EMPTY: u8 = 1;
    const WRONG: u8 = 2;

    pub fn new() -> Self {
        Self { edges: Vec::new() }
    }

    // `dims` is the part size with padding excluded. `states` holds one state per padded cell, X fastest, then Z,
    // then Y, with `dims + 2` cells per axis. Padding cells are ignored. Clears `out`, fills it and returns its
    // length, at most `MAX_QUADS * MAX_MESHES`. An outlined strip is pushed as its dark strip first and the coloured
    // strip after it, so the later quad draws over the earlier one.
    pub fn build(
        &mut self,
        dims: [u32; 3],
        states: &[GhostCellState],
        look: &GhostBorderLook,
        out: &mut Vec<GhostBorderQuad>,
    ) -> usize {
        out.clear();
        let inner = [dims[0] as usize, dims[1] as usize, dims[2] as usize];
        let padded = [inner[0] + 2, inner[1] + 2, inner[2] + 2];
        let nodes = [padded[0] + 1, padded[1] + 1, padded[2] + 1];
        let per_axis = nodes[0] * nodes[1] * nodes[2];
        self.edges.clear();
        self.edges.resize(per_axis * 3, 0);

        for y in 1..=inner[1] {
            for z in 1..=inner[2] {
                for x in 1..=inner[0] {
                    let value = match Self::state_at(states, padded, [x, y, z]) {
                        GhostCellState::Empty => Self::EMPTY,
                        GhostCellState::Wrong => Self::WRONG,
                        _ => continue,
                    };
                    self.mark_cell(nodes, per_axis, [x, y, z], value);
                }
            }
        }

        'edges: for axis in 0..3 {
            for y in 0..nodes[1] {
                for z in 0..nodes[2] {
                    for x in 0..nodes[0] {
                        let value = self.edges[axis * per_axis + Self::node_index(nodes, [x, y, z])];
                        if value == 0 {
                            continue;
                        }
                        let rgba = if value == Self::WRONG { look.colours.wrong } else { look.colours.empty };
                        if !Self::push_edge(out, states, padded, axis, [x, y, z], look, rgba) {
                            break 'edges;
                        }
                    }
                }
            }
        }

        'crosses: for y in 1..=inner[1] {
            for z in 1..=inner[2] {
                for x in 1..=inner[0] {
                    if Self::state_at(states, padded, [x, y, z]) != GhostCellState::Wrong {
                        continue;
                    }
                    if !Self::push_cross(out, [x, y, z], look, look.colours.wrong) {
                        break 'crosses;
                    }
                }
            }
        }

        out.len()
    }

    // Empties a slot's quad buffer and gives its allocation back when it grew past one mesh's quads.
    pub fn release(quads: &mut Vec<GhostBorderQuad>) {
        quads.clear();
        if quads.capacity() > Self::MAX_QUADS {
            quads.shrink_to(0);
        }
    }

    // The quads of one build split into the runs that make one mesh each, at most `MAX_MESHES` of them.
    pub fn mesh_chunks(quads: &[GhostBorderQuad]) -> impl Iterator<Item = &[GhostBorderQuad]> {
        quads.chunks(Self::MAX_QUADS).take(Self::MAX_MESHES)
    }

    fn state_at(states: &[GhostCellState], padded: [usize; 3], cell: [usize; 3]) -> GhostCellState {
        let index = (cell[1] * padded[2] + cell[2]) * padded[0] + cell[0];
        states.get(index).copied().unwrap_or_default()
    }

    fn node_index(nodes: [usize; 3], node: [usize; 3]) -> usize {
        (node[1] * nodes[2] + node[2]) * nodes[0] + node[0]
    }

    fn mark_cell(&mut self, nodes: [usize; 3], per_axis: usize, cell: [usize; 3], value: u8) {
        for axis in 0..3 {
            let (b, c) = Self::cross_axes(axis);
            for db in 0..2 {
                for dc in 0..2 {
                    let mut node = cell;
                    node[b] += db;
                    node[c] += dc;
                    let slot = &mut self.edges[axis * per_axis + Self::node_index(nodes, node)];
                    *slot = (*slot).max(value);
                }
            }
        }
    }

    // The two axes across an edge that runs along `axis`.
    fn cross_axes(axis: usize) -> (usize, usize) {
        match axis {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        }
    }

    // The offsets along the two cross axes of an edge that move a strip away from the empty and wrong cells that
    // touch the edge, one scan of the four cells for both.
    fn outward(states: &[GhostCellState], padded: [usize; 3], axis: usize, node: [usize; 3]) -> (f32, f32) {
        let (b, c) = Self::cross_axes(axis);
        let mut toward = [0i32; 2];
        for db in 0..2usize {
            for dc in 0..2usize {
                let (Some(cb), Some(cc)) = ((node[b] + db).checked_sub(1), (node[c] + dc).checked_sub(1)) else {
                    continue;
                };
                let mut cell = node;
                cell[b] = cb;
                cell[c] = cc;
                if cell[0] >= padded[0] || cell[1] >= padded[1] || cell[2] >= padded[2] {
                    continue;
                }
                if matches!(Self::state_at(states, padded, cell), GhostCellState::Empty | GhostCellState::Wrong) {
                    toward[0] += if db == 1 { 1 } else { -1 };
                    toward[1] += if dc == 1 { 1 } else { -1 };
                }
            }
        }
        // marked cells on both sides still move the strip off the shared face, to the positive side
        let offset = |toward: i32| match toward.signum() {
            1 => -Self::INFLATE,
            _ => Self::INFLATE,
        };
        (offset(toward[0]), offset(toward[1]))
    }

    // Two crossed strips along one lattice edge, each facing away from the marked cells. An outlined edge pushes its
    // dark strips first.
    fn push_edge(
        out: &mut Vec<GhostBorderQuad>,
        states: &[GhostCellState],
        padded: [usize; 3],
        axis: usize,
        node: [usize; 3],
        look: &GhostBorderLook,
        rgba: [u8; 4],
    ) -> bool {
        let (b, c) = Self::cross_axes(axis);
        let (out_b, out_c) = Self::outward(states, padded, axis, node);
        let b0 = node[b] as f32 + out_b;
        let c0 = node[c] as f32 + out_c;
        // the strip in the plane of `c` has `c` as its normal axis, the strip in the plane of `b` has `b`
        let facing = [(c, out_c >= 0.0), (b, out_b >= 0.0)];
        let start = node[axis] as f32;

        // each strip starts at the node edge and runs away from the marked cells, to the positive side when they lie on both, so it is never on the plane of a cell face
        let strips = |width: f32| {
            let b1 = b0 + out_b.signum() * width;
            let c1 = c0 + out_c.signum() * width;
            let point = |along: f32, pb: f32, pc: f32| {
                let mut p = [0.0f32; 3];
                p[axis] = along;
                p[b] = pb;
                p[c] = pc;
                p
            };
            let end = start + 1.0;
            [
                // Strip in the plane of `c`, spanning `b`.
                [point(start, b0, c0), point(end, b0, c0), point(end, b1, c0), point(start, b1, c0)],
                // Strip in the plane of `b`, spanning `c`.
                [point(start, b0, c0), point(end, b0, c0), point(end, b0, c1), point(start, b0, c1)],
            ]
        };

        // the corner order does not depend on the width, so one turn test per strip serves the rim and the colour
        let colour = strips(look.width.blocks());
        let flips = [
            Self::needs_flip(colour[0], facing[0].0, facing[0].1),
            Self::needs_flip(colour[1], facing[1].0, facing[1].1),
        ];
        if look.outlined {
            let rim = Self::rim(rgba);
            for (corners, flip) in strips(look.width.rim_blocks()).into_iter().zip(flips) {
                if !Self::push_quad(out, corners, flip, rim) {
                    return false;
                }
            }
        }
        for (corners, flip) in colour.into_iter().zip(flips) {
            if !Self::push_quad(out, corners, flip, rgba) {
                return false;
            }
        }
        true
    }

    // An X on the top face of a wrong cell.
    fn push_cross(out: &mut Vec<GhostBorderQuad>, cell: [usize; 3], look: &GhostBorderLook, rgba: [u8; 4]) -> bool {
        let y = cell[1] as f32 + 1.0 + Self::INFLATE;
        let (x0, z0) = (cell[0] as f32, cell[2] as f32);
        let (x1, z1) = (x0 + 1.0, z0 + 1.0);

        let strips = |width: f32| {
            // Half the strip width, split over both axes of the diagonal.
            let d = width * 0.5 * std::f32::consts::FRAC_1_SQRT_2;
            [
                [[x0 + d, y, z0 - d], [x1 + d, y, z1 - d], [x1 - d, y, z1 + d], [x0 - d, y, z0 + d]],
                [[x1 + d, y, z0 + d], [x0 + d, y, z1 + d], [x0 - d, y, z1 - d], [x1 - d, y, z0 - d]],
            ]
        };

        let colour = strips(look.width.blocks());
        let flips = [Self::needs_flip(colour[0], 1, true), Self::needs_flip(colour[1], 1, true)];
        if look.outlined {
            let rim = Self::rim(rgba);
            for (corners, flip) in strips(look.width.rim_blocks()).into_iter().zip(flips) {
                if !Self::push_quad(out, corners, flip, rim) {
                    return false;
                }
            }
        }
        for (corners, flip) in colour.into_iter().zip(flips) {
            if !Self::push_quad(out, corners, flip, rgba) {
                return false;
            }
        }
        true
    }

    // The dark colour under a strip of colour `rgba`.
    fn rim(rgba: [u8; 4]) -> [u8; 4] {
        [Self::RIM_RGB[0], Self::RIM_RGB[1], Self::RIM_RGB[2], rgba[3]]
    }

    // Whether a flat quad must run in reverse to look along the positive direction of `normal_axis` when
    // `positive`, else along the negative one.
    fn needs_flip(corners: [[f32; 3]; 4], normal_axis: usize, positive: bool) -> bool {
        let (u, v) = Self::cross_axes(normal_axis);
        let edge_a = [corners[1][u] - corners[0][u], corners[1][v] - corners[0][v]];
        let edge_b = [corners[3][u] - corners[0][u], corners[3][v] - corners[0][v]];
        // the normal component along the axis of (corner 1 - corner 0) x (corner 3 - corner 0); the cross product's
        // Y term is the negative of the (x, z) determinant
        let mut turn = edge_a[0] * edge_b[1] - edge_a[1] * edge_b[0];
        if normal_axis == 1 {
            turn = -turn;
        }
        (turn > 0.0) != positive
    }

    // Pushes a flat quad, in reverse when `flip`. Returns false when the cap stops it.
    fn push_quad(out: &mut Vec<GhostBorderQuad>, corners: [[f32; 3]; 4], flip: bool, rgba: [u8; 4]) -> bool {
        if out.len() >= Self::MAX_QUADS * Self::MAX_MESHES {
            return false;
        }
        let corners = if flip { [corners[3], corners[2], corners[1], corners[0]] } else { corners };
        out.push(GhostBorderQuad { corners, rgba });
        true
    }
}

impl Default for GhostBorder {
    fn default() -> Self {
        Self::new()
    }
}
