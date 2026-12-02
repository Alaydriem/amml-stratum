use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use stratum_core::services::{GhostBorder, GhostBorderMerge};
use stratum_core::structs::ghost::{
    GhostBorderColours, GhostBorderLook, GhostBorderQuad, GhostBorderWidth, GhostCellState,
};

// A quad of the loader's layout: four corners and one colour, 52 bytes as `GhostBorderQuad` is.
#[repr(C)]
#[derive(Clone, Copy)]
struct BenchColourQuad {
    corners: [[f32; 3]; 4],
    rgba: [u8; 4],
}

// Builds the layers the border bench runs on.
struct BenchBorder;

impl BenchBorder {
    const COLOURS: GhostBorderColours = GhostBorderColours { empty: [86, 180, 233, 255], wrong: [230, 159, 0, 255] };
    const PLAIN: GhostBorderLook =
        GhostBorderLook { colours: Self::COLOURS, width: GhostBorderWidth::Thin, outlined: false };
    const OUTLINED_THICK: GhostBorderLook =
        GhostBorderLook { colours: Self::COLOURS, width: GhostBorderWidth::Thick, outlined: true };

    // A padded grid of one layer, with `pick(x, z)` for each interior cell.
    fn layer(dims: [u32; 3], pick: impl Fn(usize, usize) -> GhostCellState) -> Vec<GhostCellState> {
        let (px, py, pz) = (dims[0] as usize + 2, dims[1] as usize + 2, dims[2] as usize + 2);
        let mut states = vec![GhostCellState::None; px * py * pz];
        for z in 1..=dims[2] as usize {
            for x in 1..=dims[0] as usize {
                states[(pz + z) * px + x] = pick(x, z);
            }
        }
        states
    }

    fn run(c: &mut Criterion, name: &str, dims: [u32; 3], states: &[GhostCellState], look: GhostBorderLook) {
        let mut border = GhostBorder::new();
        let mut out: Vec<GhostBorderQuad> = Vec::new();
        c.bench_function(name, |b| b.iter(|| black_box(border.build(dims, black_box(states), &look, &mut out))));
    }

    // Merges 13 full-layer slots of the all-empty pattern, as the renderer does when the listed set changes, converting each quad into a loader-layout quad in the same pass.
    fn merge(c: &mut Criterion, states: &[GhostCellState]) {
        let mut quads: Vec<GhostBorderQuad> = Vec::new();
        GhostBorder::new().build([16, 1, 16], states, &Self::PLAIN, &mut quads);
        let mut merge = GhostBorderMerge::new();
        let mut out: Vec<BenchColourQuad> = Vec::new();
        c.bench_function("ghost_border/merge_13_layers_all_empty", |b| {
            b.iter(|| {
                let parts = (0..13).map(|slot| ([slot * 16, 64, 0], quads.as_slice()));
                black_box(merge.merge_with(parts, &mut out, |q| BenchColourQuad { corners: q.corners, rgba: q.rgba }))
            })
        });
    }

    fn drive(c: &mut Criterion) {
        let all_wrong = Self::layer([16, 1, 16], |_, _| GhostCellState::Wrong);
        Self::run(c, "ghost_border/16x1x16_all_wrong", [16, 1, 16], &all_wrong, Self::PLAIN);
        Self::run(c, "ghost_border/16x1x16_all_wrong_outlined_thick", [16, 1, 16], &all_wrong, Self::OUTLINED_THICK);

        let checker =
            Self::layer(
                [16, 1, 16],
                |x, z| {
                    if (x + z) % 2 == 0 { GhostCellState::Empty } else { GhostCellState::Match }
                },
            );
        Self::run(c, "ghost_border/16x1x16_checkerboard", [16, 1, 16], &checker, Self::PLAIN);

        let all_empty = Self::layer([16, 1, 16], |_, _| GhostCellState::Empty);
        Self::merge(c, &all_empty);

        let single = Self::layer([1, 1, 1], |_, _| GhostCellState::Empty);
        Self::run(c, "ghost_border/single_cell", [1, 1, 1], &single, Self::PLAIN);
    }
}

fn ghost_border(c: &mut Criterion) {
    BenchBorder::drive(c);
}

criterion_group!(benches, ghost_border);
criterion_main!(benches);
