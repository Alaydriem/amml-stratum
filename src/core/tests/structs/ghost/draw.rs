use stratum_core::structs::ghost::GhostDraw;
use stratum_core::structs::marker::Rotation;

const TURNS: [Rotation; 3] = [Rotation::R90, Rotation::R180, Rotation::R270];
const PIVOT: [i32; 3] = [5, 64, -3];

// Where the draw puts a point of its mesh, by the rule on `GhostDraw`.
fn place(draw: &GhostDraw, point: [f32; 3]) -> [f32; 3] {
    let scaled = [0, 1, 2].map(|axis| (draw.offset[axis] as f32 + point[axis]) * draw.scale);
    let turned = draw.turn.turn_vector(scaled);
    [0, 1, 2].map(|axis| draw.origin[axis] as f32 + turned[axis])
}

#[test]
fn a_turned_draw_puts_each_cell_where_the_turned_build_has_it() {
    let draw = GhostDraw { slot: 1, origin: [16, 64, -16], offset: [0; 3], scale: 1.0, turn: Rotation::R0 };
    for turn in TURNS {
        let turned = draw.turned(turn, PIVOT, [0; 3], [1; 3]);
        for cell in [[0, 0, 0], [15, 3, 0], [2, 7, 9]] {
            let from_pivot = [0, 1, 2].map(|axis| i64::from(draw.origin[axis] + cell[axis] - PIVOT[axis]));
            let expected = turn.turn_offset(from_pivot);
            let expected = [0, 1, 2].map(|axis| expected[axis] as f32 + PIVOT[axis] as f32 + 0.5);
            assert_eq!(place(&turned, cell.map(|value| value as f32 + 0.5)), expected, "{turn:?} {cell:?}");
        }
    }
}

#[test]
fn two_turns_draw_as_one_turn_of_their_sum() {
    let draw = GhostDraw { slot: 1, origin: [16, 64, -16], offset: [0; 3], scale: 1.0, turn: Rotation::R0 };

    let twice = draw.turned(Rotation::R90, PIVOT, [0; 3], [1; 3]).turned(Rotation::R180, PIVOT, [0; 3], [1; 3]);

    assert_eq!(twice, draw.turned(Rotation::R270, PIVOT, [0; 3], [1; 3]));
}

#[test]
fn a_turned_mini_ghost_keeps_its_high_edges_on_the_new_corner() {
    let size = [20_u32, 6, 8];
    let draw = GhostDraw { slot: 1, origin: [0, 64, 0], offset: [-20, 0, -8], scale: 0.1, turn: Rotation::R0 };
    let corner = [30, 64, 40];
    for turn in TURNS {
        let turned_size = turn.turn_size(size);
        let turned = draw.turned(turn, PIVOT, corner, turned_size);
        let ends = [place(&turned, [0.0; 3]), place(&turned, size.map(|side| side as f32))];
        for axis in [0, 2] {
            let (low, high) = (ends[0][axis].min(ends[1][axis]), ends[0][axis].max(ends[1][axis]));
            assert!((high - corner[axis] as f32).abs() < 1e-3, "{turn:?} high edge {high}");
            assert!((high - low - turned_size[axis] as f32 * 0.1).abs() < 1e-3, "{turn:?} length");
        }
        assert_eq!(ends[0][1], 64.0);
    }
}
