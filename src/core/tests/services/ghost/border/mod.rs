mod listing;
mod merge;

use stratum_core::services::GhostBorder;
use stratum_core::structs::ghost::{
    GhostBorderColours, GhostBorderLook, GhostBorderQuad, GhostBorderWidth, GhostCellState,
};

const COLOURS: GhostBorderColours = GhostBorderColours { empty: [1, 2, 3, 4], wrong: [5, 6, 7, 8] };
const LOOK: GhostBorderLook = GhostBorderLook { colours: COLOURS, width: GhostBorderWidth::Thin, outlined: false };

struct Layer {
    dims: [u32; 3],
    states: Vec<GhostCellState>,
}

impl Layer {
    fn new(dims: [u32; 3]) -> Self {
        let count = (dims[0] as usize + 2) * (dims[1] as usize + 2) * (dims[2] as usize + 2);
        Self { dims, states: vec![GhostCellState::None; count] }
    }

    fn filled(dims: [u32; 3], state: GhostCellState) -> Self {
        let mut layer = Self::new(dims);
        for y in 1..=dims[1] as usize {
            for z in 1..=dims[2] as usize {
                for x in 1..=dims[0] as usize {
                    layer.set([x, y, z], state);
                }
            }
        }
        layer
    }

    fn set(&mut self, cell: [usize; 3], state: GhostCellState) {
        let px = self.dims[0] as usize + 2;
        let pz = self.dims[2] as usize + 2;
        self.states[(cell[1] * pz + cell[2]) * px + cell[0]] = state;
    }

    fn build(&self) -> Vec<GhostBorderQuad> {
        self.build_with(&LOOK)
    }

    fn build_with(&self, look: &GhostBorderLook) -> Vec<GhostBorderQuad> {
        let mut out = Vec::new();
        let count = GhostBorder::new().build(self.dims, &self.states, look, &mut out);
        assert_eq!(count, out.len());
        out
    }

    // The narrow side of a strip quad: its smallest non-zero extent over the three axes.
    fn strip_width(quad: &GhostBorderQuad) -> f32 {
        (0..3)
            .map(|axis| Self::span(quad.corners.map(|c| c[axis])))
            .filter(|span| *span > 1e-6)
            .fold(f32::MAX, f32::min)
    }

    fn span(values: [f32; 4]) -> f32 {
        let high = values.iter().copied().fold(f32::MIN, f32::max);
        let low = values.iter().copied().fold(f32::MAX, f32::min);
        high - low
    }
}

#[test]
fn match_and_none_cells_give_no_quads() {
    let mut layer = Layer::new([2, 2, 2]);
    layer.set([1, 1, 1], GhostCellState::Match);

    assert!(layer.build().is_empty());
}

#[test]
fn single_empty_cell_gives_twelve_edges() {
    let mut layer = Layer::new([1, 1, 1]);
    layer.set([1, 1, 1], GhostCellState::Empty);

    let out = layer.build();

    assert_eq!(out.len(), 12 * 2);
    assert!(out.iter().all(|quad| quad.rgba == COLOURS.empty));
}

#[test]
fn single_wrong_cell_adds_top_cross() {
    let mut layer = Layer::new([1, 1, 1]);
    layer.set([1, 1, 1], GhostCellState::Wrong);

    let out = layer.build();
    let plane = 2.0 + GhostBorder::INFLATE;
    let wide = GhostBorderWidth::Thin.blocks() * 1.5;
    let cross = out
        .iter()
        .filter(|quad| {
            quad.corners.iter().all(|c| (c[1] - plane).abs() < 1e-6)
                && Layer::span(quad.corners.map(|c| c[0])) > wide
                && Layer::span(quad.corners.map(|c| c[2])) > wide
        })
        .count();

    assert_eq!(out.len(), 12 * 2 + 2);
    assert!(out.iter().all(|quad| quad.rgba == COLOURS.wrong));
    assert_eq!(cross, 2);
}

#[test]
fn shared_edge_drawn_once() {
    let mut layer = Layer::new([2, 1, 1]);
    layer.set([1, 1, 1], GhostCellState::Empty);
    layer.set([2, 1, 1], GhostCellState::Empty);

    assert_eq!(layer.build().len(), (12 + 12 - 4) * 2);
}

#[test]
fn shared_edge_between_empty_and_wrong_takes_wrong_colour() {
    let mut layer = Layer::new([2, 1, 1]);
    layer.set([1, 1, 1], GhostCellState::Empty);
    layer.set([2, 1, 1], GhostCellState::Wrong);

    let out = layer.build();
    let wrong = out.iter().filter(|quad| quad.rgba == COLOURS.wrong).count();
    let empty = out.iter().filter(|quad| quad.rgba == COLOURS.empty).count();

    assert_eq!(wrong, 12 * 2 + 2);
    assert_eq!(empty, 8 * 2);
}

#[test]
fn padding_cells_give_no_quads() {
    let mut layer = Layer::new([2, 2, 2]);
    layer.set([0, 1, 1], GhostCellState::Wrong);
    layer.set([3, 3, 3], GhostCellState::Empty);
    layer.set([1, 0, 1], GhostCellState::Empty);

    assert!(layer.build().is_empty());
}

// The front-face normal of a quad: (corner 1 - corner 0) x (corner 3 - corner 0).
fn normal(quad: &GhostBorderQuad) -> [f32; 3] {
    let c = quad.corners;
    let a: [f32; 3] = std::array::from_fn(|i| c[1][i] - c[0][i]);
    let b: [f32; 3] = std::array::from_fn(|i| c[3][i] - c[0][i]);
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[test]
fn each_strip_faces_away_from_marked_cells() {
    let mut layer = Layer::new([3, 1, 3]);
    layer.set([2, 1, 2], GhostCellState::Empty);
    for (x, z) in [(1, 1), (2, 1), (3, 1), (1, 2), (3, 2), (1, 3), (2, 3), (3, 3)] {
        layer.set([x, 1, z], GhostCellState::Match);
    }

    let out = layer.build();

    assert_eq!(out.len(), 24);
    let centre = [2.5f32, 1.5, 2.5];
    for quad in &out {
        let n = normal(quad);
        let axis = (0..3).max_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs())).unwrap();
        let mid: f32 = quad.corners.iter().map(|c| c[axis]).sum::<f32>() / 4.0;
        // the strip lies in a plane just outside the cell, so its side away from the cell is its side of the centre
        assert!(n[axis] * (mid - centre[axis]) > 0.0, "strip {quad:?} faces the cell");
    }
}

#[test]
fn strip_with_no_outward_side_faces_default_axis() {
    let layer = Layer::filled([2, 1, 2], GhostCellState::Empty);

    let out = layer.build();

    // the vertical edge at the middle of the four cells has cells on every side, so its strips take the default
    let plane = 2.0 + GhostBorder::INFLATE;
    let in_plane = |axis: usize| {
        out.iter().filter(|quad| quad.corners.iter().all(|c| (c[axis] - plane).abs() < 1e-6)).collect::<Vec<_>>()
    };
    for axis in [0, 2] {
        let strips = in_plane(axis);
        assert!(!strips.is_empty());
        assert!(strips.iter().all(|quad| normal(quad)[axis] > 0.0), "axis {axis} strips face the default side");
    }
}

#[test]
fn strips_of_a_lone_cell_do_not_cover_its_faces() {
    let mut layer = Layer::new([1, 1, 1]);
    layer.set([1, 1, 1], GhostCellState::Empty);

    let out = layer.build();

    // a strip over a face of the ghost block is only the gap in front of it and flickers against it
    for corner in out.iter().flat_map(|quad| quad.corners) {
        for (axis, value) in corner.iter().enumerate() {
            assert!(!(*value > 1.0 + 1e-6 && *value < 2.0 - 1e-6), "corner {corner:?} is over the cell on axis {axis}");
        }
    }
}

#[test]
fn no_strip_lies_on_a_cell_face_between_marked_cells() {
    let layer = Layer::filled([3, 1, 3], GhostCellState::Empty);

    let out = layer.build();

    // a strip on a whole-cell plane shares that plane with the ghost block faces and flickers against them
    for quad in &out {
        let n = normal(quad);
        let axis = (0..3).max_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs())).unwrap();
        let plane = quad.corners[0][axis];
        assert!((plane - plane.round()).abs() > 1e-4, "strip {quad:?} lies on the cell face at {plane}");
    }
}

fn assert_faces_away(out: &[GhostBorderQuad], centre: [f32; 3]) {
    for quad in out {
        let n = normal(quad);
        let axis = (0..3).max_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs())).unwrap();
        let mid: f32 = quad.corners.iter().map(|c| c[axis]).sum::<f32>() / 4.0;
        // a cross strip lies on the cell's top plane and faces up; an edge strip faces away from the centre
        if quad.corners.iter().all(|c| (c[1] - 2.0 - GhostBorder::INFLATE).abs() < 1e-6) {
            assert!(n[1] > 0.0);
        } else {
            assert!(n[axis] * (mid - centre[axis]) > 0.0, "strip {quad:?} faces the cell");
        }
    }
}

#[test]
fn outlined_edge_strips_face_away_from_the_cell() {
    let mut layer = Layer::new([1, 1, 1]);
    layer.set([1, 1, 1], GhostCellState::Empty);
    let look = GhostBorderLook { outlined: true, ..LOOK };

    let out = layer.build_with(&look);

    assert_eq!(out.len(), 48);
    assert_faces_away(&out, [1.5, 1.5, 1.5]);
}

#[test]
fn release_gives_back_a_buffer_past_one_mesh() {
    let layer = Layer::filled([18, 18, 18], GhostCellState::Wrong);
    let mut out = layer.build();
    assert!(out.capacity() > GhostBorder::MAX_QUADS);

    GhostBorder::release(&mut out);

    assert!(out.is_empty());
    assert!(out.capacity() <= GhostBorder::MAX_QUADS);
}

#[test]
fn release_keeps_a_small_buffer() {
    let layer = Layer::filled([16, 1, 16], GhostCellState::Wrong);
    let mut out = layer.build();
    let capacity = out.capacity();
    assert!(capacity <= GhostBorder::MAX_QUADS);

    GhostBorder::release(&mut out);

    assert!(out.is_empty());
    assert_eq!(out.capacity(), capacity);
}

#[test]
fn edges_sit_outside_the_cell() {
    let mut layer = Layer::new([1, 1, 1]);
    layer.set([1, 1, 1], GhostCellState::Empty);

    let out = layer.build();
    let reach = GhostBorder::INFLATE + GhostBorderWidth::Thin.blocks();

    for corner in out.iter().flat_map(|quad| quad.corners) {
        let near = (0..3).all(|axis| {
            let v = corner[axis];
            (1.0 - v).abs().min((2.0 - v).abs()) <= reach + 1e-6
        });
        let strictly_inside = (0..3).all(|axis| {
            corner[axis] > 1.0 + GhostBorder::INFLATE + 1e-6 && corner[axis] < 2.0 - GhostBorder::INFLATE - 1e-6
        });

        assert!(near, "corner {corner:?} is far from the cell");
        assert!(!strictly_inside, "corner {corner:?} is inside the cell");
    }
}

#[test]
fn full_layer_all_wrong_fits_under_cap() {
    let layer = Layer::filled([16, 1, 16], GhostCellState::Wrong);

    assert_eq!(layer.build().len(), 3266);
}

#[test]
fn output_stops_at_two_mesh_cap() {
    let layer = Layer::filled([18, 18, 18], GhostCellState::Wrong);

    assert_eq!(layer.build().len(), GhostBorder::MAX_QUADS * GhostBorder::MAX_MESHES);
}

#[test]
fn width_sets_strip_width() {
    let mut layer = Layer::new([1, 1, 1]);
    layer.set([1, 1, 1], GhostCellState::Empty);
    let widest = |width| {
        let look = GhostBorderLook { width, ..LOOK };
        layer.build_with(&look).iter().map(Layer::strip_width).fold(0.0f32, f32::max)
    };

    let thin = widest(GhostBorderWidth::Thin);
    let medium = widest(GhostBorderWidth::Medium);
    let thick = widest(GhostBorderWidth::Thick);

    assert!((thin - GhostBorderWidth::Thin.blocks()).abs() < 1e-5);
    assert!((medium - 2.0 * thin).abs() < 1e-5);
    assert!((thick - 3.0 * thin).abs() < 1e-5);
}

#[test]
fn outlined_adds_rim_strips_first() {
    let mut layer = Layer::new([1, 1, 1]);
    layer.set([1, 1, 1], GhostCellState::Empty);
    let look = GhostBorderLook { outlined: true, ..LOOK };

    let out = layer.build_with(&look);

    assert_eq!(out.len(), 12 * 4);
    for edge in out.chunks(4) {
        assert!(edge[..2].iter().all(|quad| quad.rgba == [16, 16, 16, COLOURS.empty[3]]));
        assert!(edge[2..].iter().all(|quad| quad.rgba == COLOURS.empty));
    }
}

#[test]
fn outlined_rim_is_wider_than_its_strip() {
    let mut layer = Layer::new([1, 1, 1]);
    layer.set([1, 1, 1], GhostCellState::Empty);
    let look = GhostBorderLook { outlined: true, ..LOOK };

    let out = layer.build_with(&look);

    assert!((Layer::strip_width(&out[0]) - GhostBorderWidth::Thin.blocks() * 1.5).abs() < 1e-5);
    assert!((Layer::strip_width(&out[3]) - GhostBorderWidth::Thin.blocks()).abs() < 1e-5);
}

#[test]
fn outlined_wrong_cross_has_rim_first() {
    let mut layer = Layer::new([1, 1, 1]);
    layer.set([1, 1, 1], GhostCellState::Wrong);
    let look = GhostBorderLook { outlined: true, ..LOOK };

    let out = layer.build_with(&look);
    let cross = &out[12 * 4..];

    assert_eq!(cross.len(), 4);
    assert!(cross[..2].iter().all(|quad| quad.rgba == [16, 16, 16, COLOURS.wrong[3]]));
    assert!(cross[2..].iter().all(|quad| quad.rgba == COLOURS.wrong));
    assert!(cross.iter().all(|quad| normal(quad)[1] > 0.0));
}

#[test]
fn outlined_full_layer_all_wrong_fits_one_mesh() {
    let layer = Layer::filled([16, 1, 16], GhostCellState::Wrong);
    let look = GhostBorderLook { outlined: true, ..LOOK };

    let out = layer.build_with(&look);

    assert_eq!(out.len(), 6532);
    assert_eq!(GhostBorder::mesh_chunks(&out).count(), 1);
}

#[test]
fn mesh_chunks_split_at_one_mesh_and_stop_at_two() {
    let quad = GhostBorderQuad { corners: [[0.0; 3]; 4], rgba: [0; 4] };
    let sizes = |count: usize| {
        let quads = vec![quad; count];
        GhostBorder::mesh_chunks(&quads).map(<[GhostBorderQuad]>::len).collect::<Vec<_>>()
    };

    assert_eq!(sizes(GhostBorder::MAX_QUADS), vec![GhostBorder::MAX_QUADS]);
    assert_eq!(sizes(GhostBorder::MAX_QUADS + 1), vec![GhostBorder::MAX_QUADS, 1]);
    assert_eq!(sizes(GhostBorder::MAX_QUADS * 3).len(), GhostBorder::MAX_MESHES);
    assert!(sizes(0).is_empty());
}

#[test]
fn buffers_reused_between_builds() {
    let layer = Layer::filled([16, 1, 16], GhostCellState::Wrong);
    let mut border = GhostBorder::new();
    let mut out = Vec::new();

    border.build(layer.dims, &layer.states, &LOOK, &mut out);
    let capacity = out.capacity();
    let first = out.clone();
    border.build(layer.dims, &layer.states, &LOOK, &mut out);

    assert_eq!(out.capacity(), capacity);
    assert_eq!(out, first);
}
