use crate::services::ghost::GhostBorder;
use crate::structs::ghost::GhostBorderQuad;

// Joins the border quads of many slots into one list in one shared space, so they draw as one mesh set.
pub struct GhostBorderMerge {
    // the quads the last merge left out at the cap
    dropped: usize,
}

impl GhostBorderMerge {
    // The most merged meshes one list fills; quads past `MAX_MESHES * GhostBorder::MAX_QUADS` are left out.
    pub const MAX_MESHES: usize = 8;

    // How far the merged border is drawn toward the camera, in blocks. Below `GhostBorder::INFLATE`, so a strip that
    // the nudge moves toward its face stays outside the ghost block.
    pub const SORT_NUDGE: f32 = GhostBorder::INFLATE * 0.5;

    pub fn new() -> Self {
        Self { dropped: 0 }
    }

    // `parts`: `(base, quads)` per listed border slot, `base` the world block of the slot's padded grid corner
    // 0, 0, 0. Clears `out`, then writes every quad moved by `base - anchor`, the anchor being the first part with
    // quads. Returns the anchor, or None when no part has quads. Stops at the cap; `dropped_quads` then gives the
    // quads left out.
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
        self.dropped = 0;
        let cap = Self::MAX_MESHES * GhostBorder::MAX_QUADS;
        let mut anchor: Option<[i32; 3]> = None;
        for (base, quads) in parts {
            if quads.is_empty() {
                continue;
            }
            let anchor = *anchor.get_or_insert(base);
            let shift: [f32; 3] = std::array::from_fn(|axis| (base[axis] - anchor[axis]) as f32);
            let fits = quads.len().min(cap.saturating_sub(out.len()));
            self.dropped += quads.len() - fits;
            for quad in &quads[..fits] {
                out.push(map(GhostBorderQuad {
                    corners: quad.corners.map(|corner| std::array::from_fn(|axis| corner[axis] + shift[axis])),
                    rgba: quad.rgba,
                }));
            }
        }
        anchor
    }

    // The quads the last merge left out because the merged meshes were full.
    pub fn dropped_quads(&self) -> usize {
        self.dropped
    }

    // The draw offset of a border mesh placed at `anchor`: `SORT_NUDGE` toward `camera`. The game sorts see-through
    // meshes by position, and a border at the same point as a ghost section comes out on either side of it from
    // frame to frame. Zero without a camera and when the camera is at the anchor.
    pub fn sort_offset(anchor: [i32; 3], camera: Option<[f32; 3]>) -> [f32; 3] {
        let Some(camera) = camera else { return [0.0; 3] };
        let to: [f32; 3] = std::array::from_fn(|axis| camera[axis] - anchor[axis] as f32);
        let length = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).sqrt();
        if length <= f32::EPSILON {
            return [0.0; 3];
        }
        to.map(|part| part / length * Self::SORT_NUDGE)
    }

    // The quads of one merge split into the runs that make one mesh each, at most `MAX_MESHES` of them.
    pub fn mesh_chunks<T>(quads: &[T]) -> impl Iterator<Item = &[T]> {
        quads.chunks(GhostBorder::MAX_QUADS).take(Self::MAX_MESHES)
    }
}

// a nudged strip stays outside the face it outlines
const _: () = assert!(GhostBorderMerge::SORT_NUDGE > 0.0 && GhostBorderMerge::SORT_NUDGE < GhostBorder::INFLATE);

impl Default for GhostBorderMerge {
    fn default() -> Self {
        Self::new()
    }
}
