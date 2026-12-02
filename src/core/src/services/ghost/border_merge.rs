use crate::services::ghost::GhostBorder;
use crate::structs::ghost::GhostBorderQuad;

// Joins the border quads of many slots into one list in one shared space, so they draw as one mesh set.
pub struct GhostBorderMerge;

impl GhostBorderMerge {
    // The most merged meshes one list fills; quads past `MAX_MESHES * GhostBorder::MAX_QUADS` are left out.
    pub const MAX_MESHES: usize = 8;

    pub fn new() -> Self {
        Self
    }

    // `parts`: `(base, quads)` per listed border slot, `base` the world block of the slot's padded grid corner
    // 0, 0, 0. Clears `out`, then writes every quad moved by `base - anchor`, the anchor being the first part with
    // quads. Returns the anchor, or None when no part has quads. Stops at the cap.
    pub fn merge<'a>(
        &mut self,
        parts: impl Iterator<Item = ([i32; 3], &'a [GhostBorderQuad])>,
        out: &mut Vec<GhostBorderQuad>,
    ) -> Option<[i32; 3]> {
        self.merge_with(parts, out, |quad| quad)
    }

    // `merge`, writing `map` of each moved quad, so a caller fills the buffer it builds meshes from in one pass.
    pub fn merge_with<'a, T>(
        &mut self,
        parts: impl Iterator<Item = ([i32; 3], &'a [GhostBorderQuad])>,
        out: &mut Vec<T>,
        mut map: impl FnMut(GhostBorderQuad) -> T,
    ) -> Option<[i32; 3]> {
        out.clear();
        let cap = Self::MAX_MESHES * GhostBorder::MAX_QUADS;
        let mut anchor: Option<[i32; 3]> = None;
        for (base, quads) in parts {
            if quads.is_empty() {
                continue;
            }
            let anchor = *anchor.get_or_insert(base);
            let shift: [f32; 3] = std::array::from_fn(|axis| (base[axis] - anchor[axis]) as f32);
            for quad in quads {
                if out.len() >= cap {
                    return Some(anchor);
                }
                out.push(map(GhostBorderQuad {
                    corners: quad.corners.map(|corner| std::array::from_fn(|axis| corner[axis] + shift[axis])),
                    rgba: quad.rgba,
                }));
            }
        }
        anchor
    }

    // The quads of one merge split into the runs that make one mesh each, at most `MAX_MESHES` of them.
    pub fn mesh_chunks<T>(quads: &[T]) -> impl Iterator<Item = &[T]> {
        quads.chunks(GhostBorder::MAX_QUADS).take(Self::MAX_MESHES)
    }
}

impl Default for GhostBorderMerge {
    fn default() -> Self {
        Self::new()
    }
}
