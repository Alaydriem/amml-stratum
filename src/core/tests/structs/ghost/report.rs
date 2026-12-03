use stratum_core::structs::ghost::GhostReport;

fn border(rebuilds: u32, rebuild_us: u64, dropped: u32, lost: bool) -> GhostReport {
    GhostReport {
        border_rebuilds: rebuilds,
        border_rebuild_us_max: rebuild_us,
        border_quads_dropped: dropped,
        border_lost: lost,
        ..GhostReport::new()
    }
}

#[test]
fn absorb_adds_rebuilds_and_keeps_slowest_rebuild() {
    let mut report = border(2, 900, 0, false);

    report.absorb(&border(3, 400, 0, false), 16);

    assert_eq!(report.border_rebuilds, 5);
    assert_eq!(report.border_rebuild_us_max, 900);
}

#[test]
fn absorb_takes_later_dropped_quads() {
    let mut report = border(0, 0, 120, false);

    report.absorb(&border(0, 0, 0, false), 16);

    assert_eq!(report.border_quads_dropped, 0);
}

#[test]
fn absorb_keeps_border_lost() {
    let mut report = border(0, 0, 0, true);

    report.absorb(&border(0, 0, 0, false), 16);

    assert!(report.border_lost);
}
