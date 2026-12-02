use alaydriem_stratum::ghost::CellStateMap;
use amml_api::{CellState, Rgba, Vec3};
use stratum_core::structs::ghost::{GhostBorderQuad, GhostCellState};

#[test]
fn convert_maps_each_sdk_state() {
    let from = [CellState::Wrong, CellState::None, CellState::Empty, CellState::Match];
    // a stale entry from an earlier call is dropped
    let mut to = vec![GhostCellState::Match; 9];

    CellStateMap::convert(&from, &mut to);

    assert_eq!(to, [GhostCellState::Wrong, GhostCellState::None, GhostCellState::Empty, GhostCellState::Match]);
}

#[test]
fn quad_copies_corners_and_colour_bytes() {
    let quad = GhostBorderQuad {
        corners: [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0], [10.0, 11.0, 12.0]],
        rgba: [10, 20, 30, 40],
    };

    let made = CellStateMap::quad(&quad);

    assert_eq!(made.corners[0], Vec3 { x: 1.0, y: 2.0, z: 3.0 });
    assert_eq!(made.corners[3], Vec3 { x: 10.0, y: 11.0, z: 12.0 });
    assert_eq!(made.rgba, Rgba { r: 10, g: 20, b: 30, a: 40 });
}
