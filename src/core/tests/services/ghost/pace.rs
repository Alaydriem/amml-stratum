use stratum_core::config::GhostConfig;
use stratum_core::services::GhostPace;
use stratum_core::structs::ghost::GhostReport;

const SETTING: u32 = GhostConfig::DEFAULT_CELLS_PER_FRAME;

// Drives a pace with frames of a chosen length and builds of 1 us per cell.
struct Clock {
    pace: GhostPace,
    time: f64,
}

impl Clock {
    fn new() -> Self {
        let mut pace = GhostPace::new(SETTING);
        pace.observe(&Self::built(1000, 1000));
        Self { pace, time: 0.0 }
    }

    // A report of `cells` cells that took `us` to build.
    fn built(cells: u32, us: u64) -> GhostReport {
        GhostReport { cells_built: cells, build_us_sum: us, ..GhostReport::new() }
    }

    // `count` frames of `ms` each.
    fn frames(&mut self, count: u32, ms: f64, built: bool) -> f32 {
        for _ in 0..count {
            self.time += ms / 1000.0;
            self.pace.frame(self.time, built);
        }
        self.pace.cells() as f32
    }
}

#[test]
fn the_setting_is_the_allowance_until_a_build_is_timed() {
    let mut pace = GhostPace::new(SETTING);
    assert_eq!(pace.cells(), SETTING);

    pace.observe(&GhostReport::new());

    assert_eq!(pace.cells(), SETTING);
}

#[test]
fn cheap_cells_fill_the_frame_time() {
    assert_eq!(Clock::new().pace.cells() as f32, GhostPace::START_US);
}

#[test]
fn skipped_cells_count_as_timed_work() {
    let mut pace = GhostPace::new(SETTING);

    pace.observe(&GhostReport { skipped_cells: 500, ..Clock::built(500, 1000) });

    assert_eq!(pace.cells() as f32, GhostPace::START_US);
}

#[test]
fn costly_cells_never_go_below_the_setting() {
    let mut pace = GhostPace::new(SETTING);

    pace.observe(&Clock::built(1000, 50_000));

    assert_eq!(pace.cells(), SETTING);
}

#[test]
fn a_low_setting_keeps_a_short_frame() {
    let mut pace = GhostPace::new(SETTING / 4);

    pace.observe(&Clock::built(1000, 1000));

    assert_eq!(pace.cells() as f32, GhostPace::START_US / 4.0);
}

#[test]
fn almost_free_cells_stop_at_the_cap() {
    let mut pace = GhostPace::new(SETTING);

    pace.observe(&Clock::built(4096, 1));

    assert_eq!(pace.cells(), GhostPace::MAX_CELLS);
}

#[test]
fn a_few_cells_do_not_set_the_pace() {
    let mut pace = GhostPace::new(SETTING);

    pace.observe(&Clock::built(1, 400));

    assert_eq!(pace.cells(), SETTING);
}

#[test]
fn the_pace_slows_faster_than_it_recovers() {
    let mut slowed = GhostPace::new(SETTING);
    slowed.observe(&Clock::built(1000, 1000));
    let fast = slowed.cells();
    slowed.observe(&Clock::built(1000, 3000));
    let after_slow = slowed.cells();
    slowed.observe(&Clock::built(1000, 1000));

    assert!(after_slow <= fast / 2 + 1, "{after_slow} after a slow build, {fast} before");
    assert!(slowed.cells() > after_slow);
    assert!(slowed.cells() < (fast + after_slow) / 2);
}

#[test]
fn two_frames_in_one_report_cost_the_same_as_two_reports() {
    let mut merged = Clock::built(1000, 2000);
    merged.absorb(&Clock::built(1000, 2000), 8);
    let mut pace = GhostPace::new(SETTING);

    pace.observe(&merged);

    assert_eq!(pace.cells() as f32, GhostPace::START_US / 2.0);
}

#[test]
fn a_build_that_does_not_lengthen_the_frames_gets_more_time() {
    let mut clock = Clock::new();
    clock.frames(60, 16.7, false);

    assert_eq!(clock.frames(60, 16.7, true), GhostPace::MAX_US);
}

#[test]
fn a_build_gets_at_most_half_of_a_short_frame() {
    let mut clock = Clock::new();
    clock.frames(60, 6.0, false);

    let cells = clock.frames(60, 6.0, true);

    assert!((cells - 3000.0).abs() < 10.0, "{cells}");
}

#[test]
fn a_build_that_lengthens_the_frames_gets_less_time() {
    let mut clock = Clock::new();
    clock.frames(60, 16.7, false);
    clock.frames(60, 16.7, true);

    assert_eq!(clock.frames(60, 25.0, true), GhostPace::MIN_US);
}

#[test]
fn one_hitch_does_not_slow_the_build() {
    let mut clock = Clock::new();
    clock.frames(60, 16.7, false);
    clock.frames(60, 16.7, true);

    assert_eq!(clock.frames(1, 250.0, true), GhostPace::MAX_US);
}

#[test]
fn the_next_build_starts_at_the_start_time() {
    let mut clock = Clock::new();
    clock.frames(60, 16.7, false);
    clock.frames(60, 16.7, true);

    assert_eq!(clock.frames(1, 16.7, false), GhostPace::START_US);
}
