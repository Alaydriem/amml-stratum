// What the render thread's ghost did in one telemetry window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GhostWindow {
    // Frames the ghost renderer took and reported, with or without a mesh to draw.
    pub frames: u64,
    // Merged border meshes among the meshes drawn.
    pub border_meshes_drawn: u64,
    // Times the merged border meshes were built again.
    pub border_rebuilds: u64,
    // The slowest single build of the merged border meshes.
    pub border_rebuild_max_us: u64,
    // Border quads the latest merge left out because the merged meshes were full.
    pub border_quads_dropped: u32,
    pub meshes_drawn: u64,
    pub culled: u64,
    pub block_changes: u64,
    pub skipped_cells: u64,
    pub cells_built: u64,
    pub jobs_built: u64,
    pub draw_avg_us: u64,
    pub draw_max_us: u64,
    // The build time of every frame of the window together.
    pub build_us: u64,
    // The slowest frame's build time, the sum of that frame's jobs.
    pub build_frame_max_us: u64,
}
