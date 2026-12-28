use crate::config::GhostConfig;
use crate::structs::ghost::GhostReport;

// How many cells one frame may turn into mesh. A cell of a solid build costs far less than one of a detailed
// build, so the allowance is a time per frame divided by the measured cost of a cell.
//
// The time starts at `START_US`. While a build runs it grows as long as the frames stay as short as they were
// before the build, up to half such a frame and `MAX_US`, and it shrinks when they get longer.
//
// The `cells_per_frame` setting is the lowest allowance, and a setting below the default also lowers the time.
#[derive(Debug, Clone)]
pub struct GhostPace {
    cells_per_frame: u32,
    // The eased build time of one cell; None before the first timed build.
    cell_us: Option<f32>,
    // The build time a frame aims for.
    target_us: f32,
    // When the last frame started.
    frame_at: Option<f64>,
    // The eased length of the frames that built nothing.
    idle_us: Option<f32>,
    // The eased length of the frames of the build that runs; None while nothing is built.
    busy_us: Option<f32>,
}

impl GhostPace {
    // The build time per frame a build starts with.
    pub const START_US: f32 = 4_000.0;
    // The shortest and the longest build time per frame.
    pub const MIN_US: f32 = 2_000.0;
    pub const MAX_US: f32 = 8_000.0;
    // The largest allowance: two solid sections.
    pub const MAX_CELLS: u32 = 8_192;
    // A frame with fewer cells mostly times the fixed cost of its jobs and is not used.
    const MIN_SAMPLE: u32 = 64;
    // The share of a new cost that is taken when it is higher or lower than the last.
    const SLOWER: f32 = 0.5;
    const FASTER: f32 = 0.125;
    // The share of a frame's length the averages take.
    const IDLE_EASE: f32 = 1.0 / 16.0;
    const BUSY_EASE: f32 = 1.0 / 8.0;
    // Frames this much longer than before the build shrink the time.
    const LONGER: f32 = 1.1;
    const SHRINK: f32 = 0.9;
    const GROW_US: f32 = 200.0;
    // A longer gap is a pause or a hitch, not a frame rate.
    const LONGEST_FRAME_US: f32 = 100_000.0;

    pub fn new(cells_per_frame: u32) -> Self {
        Self { cells_per_frame, cell_us: None, target_us: Self::START_US, frame_at: None, idle_us: None, busy_us: None }
    }

    pub fn set_cells_per_frame(&mut self, cells_per_frame: u32) {
        self.cells_per_frame = cells_per_frame;
    }

    // Takes the build time of a report.
    pub fn observe(&mut self, report: &GhostReport) {
        let cells = report.cells_built.saturating_add(report.skipped_cells);
        if cells < Self::MIN_SAMPLE || report.build_us_sum == 0 {
            return;
        }
        let cost = report.build_us_sum as f32 / cells as f32;
        let ease = if self.cell_us.is_some_and(|last| cost > last) { Self::SLOWER } else { Self::FASTER };
        self.cell_us = Some(Self::ease(self.cell_us, cost, ease));
    }

    // A frame starts at `time_seconds`. `built` tells whether the frame before it had jobs.
    pub fn frame(&mut self, time_seconds: f64, built: bool) {
        let Some(last) = self.frame_at.replace(time_seconds) else { return };
        let length = ((time_seconds - last) * 1e6) as f32;
        if length <= 0.0 || length > Self::LONGEST_FRAME_US {
            return;
        }
        if !built {
            self.idle_us = Some(Self::ease(self.idle_us, length, Self::IDLE_EASE));
            self.busy_us = None;
            self.target_us = Self::START_US;
            return;
        }
        let Some(idle) = self.idle_us else { return };
        let busy = Self::ease(self.busy_us.or(self.idle_us), length, Self::BUSY_EASE);
        self.busy_us = Some(busy);
        let longer = busy > idle * Self::LONGER;
        let next = if longer { self.target_us * Self::SHRINK } else { self.target_us + Self::GROW_US };
        self.target_us = next.min(idle / 2.0).clamp(Self::MIN_US, Self::MAX_US);
    }

    // The cells the next frame may build.
    pub fn cells(&self) -> u32 {
        let Some(cell_us) = self.cell_us else { return self.cells_per_frame };
        let share = (self.cells_per_frame as f32 / GhostConfig::DEFAULT_CELLS_PER_FRAME as f32).min(1.0);
        ((self.target_us * share / cell_us) as u32).min(Self::MAX_CELLS).max(self.cells_per_frame)
    }

    fn ease(last: Option<f32>, new: f32, share: f32) -> f32 {
        last.map_or(new, |last| last + (new - last) * share)
    }
}
