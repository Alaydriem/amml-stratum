use amml_api::{CellState, ColorQuad, Rgba, Vec3};
use stratum_core::structs::ghost::{GhostBorderQuad, GhostCellState};

// The one place the loader's cell states and colour quads become core's ghost border types and back.
pub struct CellStateMap;

impl CellStateMap {
    // Refills `to` with the core state of each loader state, in the same order. The capacity of `to` is reused.
    pub fn convert(from: &[CellState], to: &mut Vec<GhostCellState>) {
        to.clear();
        to.extend(from.iter().map(|state| match state {
            CellState::None => GhostCellState::None,
            CellState::Match => GhostCellState::Match,
            CellState::Empty => GhostCellState::Empty,
            CellState::Wrong => GhostCellState::Wrong,
        }));
    }

    // The loader's colour quad of one border quad: the same four corners in the same order and the same colour bytes.
    pub fn quad(quad: &GhostBorderQuad) -> ColorQuad {
        let [r, g, b, a] = quad.rgba;
        ColorQuad { corners: quad.corners.map(|[x, y, z]| Vec3 { x, y, z }), rgba: Rgba { r, g, b, a } }
    }
}
