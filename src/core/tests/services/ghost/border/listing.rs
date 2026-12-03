use stratum_core::services::GhostBorderListing;

fn listing(capacity: usize) -> GhostBorderListing {
    let mut listing = GhostBorderListing::new();
    listing.resize(capacity);
    listing
}

#[test]
fn first_check_builds() {
    let mut listing = listing(4);

    assert_eq!(listing.check([(0, [0, 64, 0])].into_iter()), None);
    assert_eq!(listing.len(), 1);
}

#[test]
fn same_list_keeps_meshes_at_first_base() {
    let mut listing = listing(4);
    let list = [(0, [0, 64, 0]), (1, [16, 64, 0])];
    listing.check(list.into_iter());

    assert_eq!(listing.check(list.into_iter()), Some([0, 64, 0]));
}

#[test]
fn list_moved_as_one_keeps_meshes_at_new_base() {
    let mut listing = listing(4);
    listing.check([(0, [0, 64, 0]), (1, [16, 64, 0])].into_iter());

    let moved = listing.check([(0, [3, 64, -2]), (1, [19, 64, -2])].into_iter());

    assert_eq!(moved, Some([3, 64, -2]));
}

#[test]
fn slots_moved_apart_build_again() {
    let mut listing = listing(4);
    listing.check([(0, [0, 64, 0]), (1, [16, 64, 0])].into_iter());

    assert_eq!(listing.check([(0, [0, 64, 0]), (1, [32, 64, 0])].into_iter()), None);
}

#[test]
fn slot_added_or_removed_builds_again() {
    let mut listing = listing(4);
    listing.check([(0, [0, 64, 0])].into_iter());

    assert_eq!(listing.check([(0, [0, 64, 0]), (1, [16, 64, 0])].into_iter()), None);
    assert_eq!(listing.check([(0, [0, 64, 0])].into_iter()), None);
}

#[test]
fn dirty_mark_builds_once() {
    let mut listing = listing(4);
    let list = [(0, [0, 64, 0])];
    listing.check(list.into_iter());

    listing.mark_dirty();

    assert_eq!(listing.check(list.into_iter()), None);
    assert_eq!(listing.check(list.into_iter()), Some([0, 64, 0]));
}

#[test]
fn transient_refusal_builds_again_next_frame() {
    let mut listing = listing(4);
    let list = [(0, [0, 64, 0])];
    listing.check(list.into_iter());

    listing.refused(true);

    assert_eq!(listing.check(list.into_iter()), None);
}

#[test]
fn lasting_refusal_waits_for_a_change() {
    let mut listing = listing(4);
    let list = [(0, [0, 64, 0])];
    listing.check(list.into_iter());

    listing.refused(false);

    assert_eq!(listing.check(list.into_iter()), Some([0, 64, 0]));
    assert_eq!(listing.check([(1, [0, 64, 0])].into_iter()), None);
}

#[test]
fn list_past_capacity_keeps_capacity_and_builds_every_frame() {
    let mut listing = listing(2);
    let list = [(0, [0, 64, 0]), (1, [16, 64, 0]), (2, [32, 64, 0])];

    assert_eq!(listing.check(list.into_iter()), None);
    assert_eq!(listing.len(), 2);
    assert_eq!(listing.check(list.into_iter()), None);
    assert_eq!(listing.len(), 2);
}

#[test]
fn resize_builds_again() {
    let mut listing = listing(4);
    let list = [(0, [0, 64, 0])];
    listing.check(list.into_iter());

    listing.resize(8);

    assert_eq!(listing.check(list.into_iter()), None);
}
