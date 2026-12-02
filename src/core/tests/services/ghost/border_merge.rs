use stratum_core::services::{GhostBorder, GhostBorderMerge};
use stratum_core::structs::ghost::GhostBorderQuad;

fn quad(x: f32, rgba: [u8; 4]) -> GhostBorderQuad {
    GhostBorderQuad { corners: [[x, 1.0, 2.0], [x + 1.0, 1.0, 2.0], [x + 1.0, 2.0, 2.0], [x, 2.0, 2.0]], rgba }
}

#[test]
fn no_parts_gives_no_anchor() {
    let mut out = vec![quad(0.0, [1, 2, 3, 4])];

    let anchor = GhostBorderMerge::new().merge(std::iter::empty(), &mut out);

    assert_eq!(anchor, None);
    assert!(out.is_empty());
}

#[test]
fn single_part_keeps_corners() {
    let quads = vec![quad(0.0, [1, 2, 3, 4]), quad(3.0, [5, 6, 7, 8])];
    let mut out = Vec::new();

    let anchor = GhostBorderMerge::new().merge([([10, 64, -3], quads.as_slice())].into_iter(), &mut out);

    assert_eq!(anchor, Some([10, 64, -3]));
    assert_eq!(out, quads);
}

#[test]
fn second_part_moves_by_base_difference() {
    let first = vec![quad(0.0, [1, 2, 3, 4])];
    let second = vec![quad(2.0, [9, 9, 9, 9])];
    let mut out = Vec::new();

    let anchor = GhostBorderMerge::new()
        .merge([([0, 64, 0], first.as_slice()), ([16, 64, -16], second.as_slice())].into_iter(), &mut out);

    assert_eq!(anchor, Some([0, 64, 0]));
    assert_eq!(out.len(), 2);
    assert_eq!(out[0], first[0]);
    assert_eq!(out[1].rgba, [9, 9, 9, 9]);
    for (moved, original) in out[1].corners.iter().zip(second[0].corners) {
        assert_eq!(*moved, [original[0] + 16.0, original[1], original[2] - 16.0]);
    }
}

#[test]
fn parts_with_no_quads_are_skipped_for_anchor() {
    let second = vec![quad(0.0, [1, 1, 1, 1])];
    let mut out = Vec::new();

    let anchor = GhostBorderMerge::new()
        .merge([([0, 0, 0], [].as_slice()), ([7, 8, 9], second.as_slice())].into_iter(), &mut out);

    assert_eq!(anchor, Some([7, 8, 9]));
    assert_eq!(out, second);
}

#[test]
fn output_stops_at_merge_cap() {
    let cap = GhostBorderMerge::MAX_MESHES * GhostBorder::MAX_QUADS;
    let part = vec![quad(0.0, [1, 1, 1, 1]); cap / 2 + 100];
    let mut out = Vec::new();

    GhostBorderMerge::new().merge(
        [([0, 0, 0], part.as_slice()), ([1, 0, 0], part.as_slice()), ([2, 0, 0], part.as_slice())].into_iter(),
        &mut out,
    );

    assert_eq!(out.len(), cap);
}

#[test]
fn buffer_reused_between_merges() {
    let big = vec![quad(0.0, [1, 1, 1, 1]); 500];
    let small = vec![quad(1.0, [2, 2, 2, 2]); 3];
    let mut merge = GhostBorderMerge::new();
    let mut out = Vec::new();
    merge.merge([([0, 0, 0], big.as_slice())].into_iter(), &mut out);
    let capacity = out.capacity();

    merge.merge([([0, 0, 0], small.as_slice())].into_iter(), &mut out);

    assert_eq!(out.len(), 3);
    assert!(out.capacity() >= capacity);
}
