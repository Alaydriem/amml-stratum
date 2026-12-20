use amml_api::testing::FakeCanvas;
use amml_api::{BlockEntityCamera, Vec3};
use stratum_core::structs::ghost::{ChestPair, GhostBlockEntity, GhostReport, SkullPose};

use crate::support::RenderRig;

fn reports(rig: &RenderRig) -> Vec<GhostReport> {
    let mut seen = Vec::new();
    rig.ghost.drain(|report| seen.push(report.clone()));
    seen
}

fn canvas() -> FakeCanvas {
    FakeCanvas { camera_position: Some(Vec3 { x: 0.0, y: 70.0, z: 0.0 }), ..FakeCanvas::default() }
}

#[test]
fn a_job_is_built_with_the_mesher_and_drawn_one_cell_back_at_its_origin() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::frame(&["minecraft:stone"], Vec::new()));
    let canvas = canvas();

    rig.render(&canvas);

    let calls = canvas.calls.borrow().clone();
    assert!(calls.iter().any(|call| call == "mesher build cells=1 quads=6"), "{calls:?}");
    let draws: Vec<_> = calls.iter().filter(|call| call.starts_with("draw ")).collect();
    assert_eq!(draws.len(), 1, "{calls:?}");
    assert!(draws[0].ends_with(" 4 63 4 yaw=0"), "{calls:?}");
    let built: Vec<_> = reports(&rig).into_iter().flat_map(|report| report.built).collect();
    assert_eq!(built.len(), 1);
    assert!(built[0].ok);
    assert_eq!(built[0].bytes, 6 * 4 * 20);
}

#[test]
fn a_renderer_with_pipeline_blocks_asks_the_mesher_for_them() {
    let rig = RenderRig::with_pipeline_blocks();
    rig.ghost.publish(&RenderRig::frame(&["minecraft:stone"], Vec::new()));
    let canvas = canvas();

    rig.render(&canvas);

    let calls = canvas.calls.borrow().clone();
    assert!(calls.iter().any(|call| call == "mesher build cells=1 quads=6 pipeline"), "{calls:?}");
}

#[test]
fn a_slot_outside_the_clip_matrix_is_culled_and_not_drawn() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::frame(&["minecraft:stone"], Vec::new()));
    // every point lands at clip x = 10 with w = 1: beyond the right plane
    let mut clip = [[0.0; 4]; 4];
    clip[3][0] = 10.0;
    clip[3][3] = 1.0;
    let canvas = FakeCanvas { clip_matrix: Some(clip), ..canvas() };

    rig.render(&canvas);

    assert!(!canvas.calls.borrow().iter().any(|call| call.starts_with("draw ")));
    assert_eq!(reports(&rig).iter().map(|report| report.culled).sum::<u32>(), 1);
}

#[test]
fn the_palette_is_resolved_once_per_palette_and_an_unknown_name_is_counted() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::frame(&["minecraft:stone", "minecraft:not_a_block"], Vec::new()));

    rig.render(&canvas());
    rig.ghost.publish(&RenderRig::repeat());
    rig.render(&canvas());

    let seen = reports(&rig);
    assert_eq!(seen.iter().filter(|report| report.palette_resolved).count(), 1);
    assert_eq!(seen.iter().map(|report| report.unknown_blocks).sum::<u32>(), 1);
}

#[test]
fn a_world_leave_forgets_the_meshes_the_loader_freed() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::frame(&["minecraft:stone"], Vec::new()));
    rig.render(&canvas());

    let held = rig.renderer.lock().unwrap().world_left(&rig.game.ctx().block_entities());

    assert_eq!(held, 1);
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 0);
}

#[test]
fn a_stale_mesh_drops_the_slots_and_asks_core_to_build_again() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::frame(&["minecraft:stone"], Vec::new()));
    rig.render(&canvas());
    reports(&rig);

    rig.game.leave_mesh_world();
    rig.ghost.publish(&RenderRig::repeat());
    rig.render(&canvas());

    assert_eq!(rig.renderer.lock().unwrap().meshes(), 0);
    assert!(reports(&rig).iter().any(|report| report.world_reset));
}

#[test]
fn a_large_chest_lead_is_made_as_a_pair_and_drawn_in_the_player_pass_only() {
    let rig = RenderRig::new();
    let lead = GhostBlockEntity::new(13, GhostBlockEntity::NONE, Some(ChestPair::PlusX), None);
    rig.ghost.publish(&RenderRig::frame(&["minecraft:chest"], vec![lead]));
    rig.render(&canvas());

    let other = rig.pass(BlockEntityCamera::Other);
    let player = rig.pass(BlockEntityCamera::Player);

    assert_eq!((other, player), (0, 1));
    let calls = rig.game.block_entities().calls();
    assert!(calls.iter().any(|call| call == "create kind=chest nbt=0 pair=1,0,0"), "{calls:?}");
    assert!(calls.iter().any(|call| call.starts_with("draw ") && call.ends_with(" 5,64,5")), "{calls:?}");
}

#[test]
fn a_floor_skull_is_made_with_its_turn_in_sixteenths() {
    let rig = RenderRig::new();
    let skull = GhostBlockEntity::new(13, GhostBlockEntity::NONE, None, Some(SkullPose::new(1, 90.0)));
    rig.ghost.publish(&RenderRig::frame(&["minecraft:skeleton_skull"], vec![skull]));
    rig.render(&canvas());

    rig.pass(BlockEntityCamera::Player);

    let calls = rig.game.block_entities().calls();
    assert!(calls.iter().any(|call| call.starts_with("create kind=skull") && call.ends_with("skull=1,4")), "{calls:?}");
}

#[test]
fn the_ghost_of_one_key_is_made_once_across_passes() {
    let rig = RenderRig::new();
    let lead = GhostBlockEntity::new(13, GhostBlockEntity::NONE, Some(ChestPair::PlusX), None);
    rig.ghost.publish(&RenderRig::frame(&["minecraft:chest"], vec![lead]));
    rig.render(&canvas());

    for _ in 0..3 {
        rig.ghost.publish(&RenderRig::repeat());
        rig.render(&canvas());
        rig.pass(BlockEntityCamera::Player);
    }

    let creates = rig.game.block_entities().calls().into_iter().filter(|call| call.starts_with("create")).count();
    assert_eq!(creates, 1);
    assert_eq!(rig.renderer.lock().unwrap().block_entities(), 1);
}

#[test]
fn a_world_whose_air_is_found_late_is_tried_again_and_built_once_found() {
    use amml_api::testing::{FakeClient, FakeWorld};
    let rig = RenderRig::new();
    let found = crate::support::StratumRig::world();
    rig.game.set_client(FakeClient {
        local_player: true,
        world_active: true,
        world: Some(FakeWorld::default()),
        ..FakeClient::default()
    });
    rig.ghost.publish(&RenderRig::frame(&["minecraft:stone"], Vec::new()));
    rig.render(&canvas());
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 0);
    reports(&rig);

    rig.game.set_client(FakeClient {
        local_player: true,
        world_active: true,
        world: Some(found),
        ..FakeClient::default()
    });
    for _ in 0..60 {
        rig.ghost.publish(&RenderRig::repeat());
        rig.render(&canvas());
    }
    assert!(reports(&rig).iter().any(|report| report.world_reset), "core is asked for a new generation");
    let mut again = RenderRig::frame(&["minecraft:stone"], Vec::new());
    again.generation = 2;
    rig.ghost.publish(&again);
    rig.render(&canvas());

    assert_eq!(rig.renderer.lock().unwrap().meshes(), 1);
}

#[test]
fn a_dimension_change_frees_the_meshes_draws_no_old_ghost_and_asks_core_for_a_new_generation() {
    let rig = RenderRig::new();
    let lead = GhostBlockEntity::new(13, GhostBlockEntity::NONE, Some(ChestPair::PlusX), None);
    rig.ghost.publish(&RenderRig::frame(&["minecraft:chest"], vec![lead]));
    rig.render(&canvas());
    reports(&rig);

    rig.renderer.lock().unwrap().dimension_changing();
    let drawn_before_the_frame = rig.pass(BlockEntityCamera::Player);
    rig.ghost.publish(&RenderRig::repeat());
    let canvas = canvas();
    rig.render(&canvas);

    assert_eq!(drawn_before_the_frame, 0, "the pass of the changing frame draws no old ghost");
    assert_eq!(canvas.frees.borrow().len(), 1);
    assert!(reports(&rig).iter().any(|report| report.world_reset));
}

#[test]
fn a_stale_block_entity_ghost_is_made_again_after_core_builds_again() {
    let rig = RenderRig::new();
    let lead = GhostBlockEntity::new(13, GhostBlockEntity::NONE, Some(ChestPair::PlusX), None);
    rig.ghost.publish(&RenderRig::frame(&["minecraft:chest"], vec![lead]));
    rig.render(&canvas());
    rig.pass(BlockEntityCamera::Player);
    reports(&rig);

    rig.game.leave_block_entity_world();
    rig.pass(BlockEntityCamera::Player);

    assert_eq!(rig.renderer.lock().unwrap().block_entities(), 0, "the freed ghosts are dropped");
    rig.ghost.publish(&RenderRig::repeat());
    rig.render(&canvas());
    assert!(reports(&rig).iter().any(|report| report.world_reset));
}

fn border_builds(canvas: &FakeCanvas) -> Vec<String> {
    canvas.calls.borrow().iter().filter(|call| call.starts_with("build quads=")).cloned().collect()
}

fn border_quads(canvas: &FakeCanvas) -> u64 {
    let builds = border_builds(canvas);
    let text = builds[0].trim_start_matches("build quads=");
    text.split_whitespace().next().unwrap().parse().unwrap()
}

fn draw_ids(canvas: &FakeCanvas) -> Vec<u64> {
    canvas
        .calls
        .borrow()
        .iter()
        .filter(|call| call.starts_with("draw "))
        .map(|call| call.split_whitespace().nth(1).unwrap().parse().unwrap())
        .collect()
}

#[test]
fn border_job_builds_border_mesh() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    let canvas = canvas();

    rig.render(&canvas);

    let builds = border_builds(&canvas);
    assert_eq!(builds.len(), 1, "{builds:?}");
    assert!(builds[0].ends_with(" style=alpha/1/0/1/full/white"), "{builds:?}");
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 2);
}

#[test]
fn job_without_border_frees_old_border_mesh() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    rig.render(&canvas());
    rig.ghost.publish(&RenderRig::plain_frame(&["minecraft:stone"], 2));
    let canvas = canvas();

    rig.render(&canvas);

    assert!(border_builds(&canvas).is_empty());
    // the old block mesh and the old border mesh
    assert_eq!(canvas.frees.borrow().len(), 2);
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 1);
}

#[test]
fn border_mesh_draws_without_ghost_mesh() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], false, 1));
    let canvas = canvas();

    rig.render(&canvas);

    let calls = canvas.calls.borrow().clone();
    assert!(calls.iter().any(|call| call == "mesher build cells=0 quads=0"), "{calls:?}");
    assert_eq!(draw_ids(&canvas).len(), 1, "{calls:?}");
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 1);
}

#[test]
fn border_mesh_freed_on_world_left_and_clear_all() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    rig.render(&canvas());
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 2);

    let mut clear = RenderRig::repeat();
    clear.clear_all = true;
    rig.ghost.publish(&clear);
    let canvas = canvas();
    rig.render(&canvas);

    assert_eq!(canvas.frees.borrow().len(), 2);
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 0);

    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 3));
    rig.render(&self::canvas());
    let held = rig.renderer.lock().unwrap().world_left(&rig.game.ctx().block_entities());

    assert_eq!(held, 2);
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 0);
}

#[test]
fn border_bytes_added_to_slot_built() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    let canvas = canvas();

    rig.render(&canvas);

    let built: Vec<_> = reports(&rig).into_iter().flat_map(|report| report.built).collect();
    assert_eq!(built.len(), 1);
    assert_eq!(built[0].bytes, 6 * 4 * 20 + border_quads(&canvas) * 4 * 20);
}

#[test]
fn border_off_without_cell_state_area() {
    let rig = RenderRig::with_border(false);
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    let canvas = canvas();

    rig.render(&canvas);

    assert!(border_builds(&canvas).is_empty());
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 1);
    let built: Vec<_> = reports(&rig).into_iter().flat_map(|report| report.built).collect();
    assert_eq!(built[0].bytes, 6 * 4 * 20);
}

#[test]
fn not_available_turns_border_off_once() {
    let rig = RenderRig::without_cell_states();
    assert!(rig.renderer.lock().unwrap().border_on());
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    let first = canvas();

    rig.render(&first);

    // the block mesh is built by the plain build, and no border mesh is made
    let calls = first.calls.borrow().clone();
    assert!(calls.iter().any(|call| call == "mesher build cells=1 quads=6"), "{calls:?}");
    assert!(border_builds(&first).is_empty());
    assert!(!rig.renderer.lock().unwrap().border_on());
    assert!(reports(&rig).iter().any(|report| report.border_lost));
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 2));
    let second = canvas();

    rig.render(&second);

    assert!(border_builds(&second).is_empty());
    assert!(!rig.renderer.lock().unwrap().border_on());
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 1);
    assert!(reports(&rig).iter().all(|report| !report.border_lost));
}

#[test]
fn border_rebuild_is_reported_once_per_change() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    let first = canvas();
    rig.render(&first);
    let built: u32 = reports(&rig).iter().map(|report| report.border_rebuilds).sum();

    let mut still = RenderRig::border_frame(&["minecraft:stone"], true, 1);
    still.jobs.clear();
    still.palette = None;
    still.block_entities = None;
    rig.ghost.publish(&still);
    rig.render(&canvas());

    assert_eq!(built, 1);
    assert_eq!(reports(&rig).iter().map(|report| report.border_rebuilds).sum::<u32>(), 0);
}

#[test]
fn merged_border_drawn_without_offset_without_camera() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    let blind = FakeCanvas { camera_position: None, ..FakeCanvas::default() };

    rig.render(&blind);

    let calls = blind.calls.borrow();
    let last = calls.iter().rev().find(|call| call.starts_with("draw ")).unwrap();
    let parts: Vec<_> = last.split_whitespace().collect();
    for part in &parts[2..5] {
        let at = part.parse::<f32>().unwrap();
        assert_eq!(at, at.round(), "{last}");
    }
}

#[test]
fn border_drawn_after_its_ghost_mesh() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    let canvas = canvas();

    rig.render(&canvas);

    let ids = draw_ids(&canvas);
    assert_eq!(ids.len(), 2);
    // the block mesh is built first, so it has the lower id
    assert!(ids[0] < ids[1], "{ids:?}");
}

#[test]
fn single_mesh_when_under_cap() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    let canvas = canvas();

    rig.render(&canvas);

    assert_eq!(border_builds(&canvas).len(), 1);
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 2);
}

#[test]
fn outlined_look_doubles_border_quads_and_bytes() {
    let plain_quads = {
        let rig = RenderRig::new();
        rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
        let canvas = canvas();
        rig.render(&canvas);
        border_quads(&canvas)
    };
    let mut frame = RenderRig::border_frame(&["minecraft:stone"], true, 1);
    frame.border_look.outlined = true;
    let rig = RenderRig::new();
    rig.ghost.publish(&frame);
    let canvas = canvas();

    rig.render(&canvas);

    assert_eq!(border_quads(&canvas), plain_quads * 2);
    let built: Vec<_> = reports(&rig).into_iter().flat_map(|report| report.built).collect();
    assert_eq!(built[0].bytes, 6 * 4 * 20 + border_quads(&canvas) * 4 * 20);
}

#[test]
fn border_meshes_are_freed_with_the_slot() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    rig.render(&canvas());
    rig.ghost.publish(&RenderRig::plain_frame(&["minecraft:stone"], 2));
    let canvas = canvas();

    rig.render(&canvas);

    assert_eq!(canvas.frees.borrow().len(), 2);
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 1);
}

fn build_quad_counts(canvas: &FakeCanvas) -> Vec<u64> {
    canvas
        .calls
        .borrow()
        .iter()
        .filter_map(|call| call.strip_prefix("build quads="))
        .map(|text| text.split_whitespace().next().unwrap().parse().unwrap())
        .collect()
}

#[test]
fn layer_of_many_slots_draws_one_border_mesh() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame_slots(&["minecraft:stone"], true, 1, &[0, 1, 2]));
    let canvas = canvas();

    rig.render(&canvas);
    let mut again = RenderRig::border_frame_slots(&["minecraft:stone"], true, 1, &[0, 1, 2]);
    again.jobs.clear();
    again.palette = None;
    again.block_entities = None;
    rig.ghost.publish(&again);
    rig.render(&canvas);

    assert_eq!(build_quad_counts(&canvas).len(), 1, "one merged build over two frames");
    let ids = draw_ids(&canvas);
    // three block meshes and one border mesh per frame; the merged mesh is built after the block meshes
    assert_eq!(ids.len(), 8, "{ids:?}");
    let border = ids[3];
    assert!(ids[..3].iter().all(|id| *id < border), "{ids:?}");
    assert_eq!(ids[7], border, "{ids:?}");
    let drawn: Vec<_> = reports(&rig).into_iter().collect();
    assert_eq!(drawn.iter().map(|report| report.border_meshes_drawn).sum::<u32>(), 2);
    assert_eq!(drawn.iter().map(|report| report.meshes_drawn).sum::<u32>(), 8);
}

#[test]
fn border_mesh_not_rebuilt_when_nothing_changed() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    let canvas = canvas();
    rig.render(&canvas);

    rig.ghost.publish(&RenderRig::repeat());
    rig.render(&canvas);

    assert_eq!(border_builds(&canvas).len(), 1);
    assert!(canvas.frees.borrow().is_empty());
}

#[test]
fn slot_rebuild_rebuilds_merged_border() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    let canvas = canvas();
    rig.render(&canvas);

    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 2));
    rig.render(&canvas);

    assert_eq!(border_builds(&canvas).len(), 2);
    // the old block mesh and the old merged mesh
    assert_eq!(canvas.frees.borrow().len(), 2);
}

#[test]
fn slot_leaving_the_draw_list_rebuilds_merged_border() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame_slots(&["minecraft:stone"], true, 1, &[0, 1]));
    let canvas = canvas();
    rig.render(&canvas);

    // slot 1 stays built but is no longer listed
    rig.ghost.publish(&RenderRig::repeat());
    rig.render(&canvas);

    let counts = build_quad_counts(&canvas);
    assert_eq!(counts.len(), 2, "{counts:?}");
    assert_eq!(counts[0], counts[1] * 2);
    assert_eq!(canvas.frees.borrow().len(), 1);
}

#[test]
fn freed_slot_drops_its_border_quads() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame_slots(&["minecraft:stone"], true, 1, &[0, 1]));
    let canvas = canvas();
    rig.render(&canvas);

    let mut free = RenderRig::repeat();
    free.frees = vec![1];
    rig.ghost.publish(&free);
    rig.render(&canvas);

    let counts = build_quad_counts(&canvas);
    assert_eq!(counts.len(), 2, "{counts:?}");
    assert_eq!(counts[0], counts[1] * 2);
}

#[test]
fn stale_frees_merged_border() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 1));
    rig.render(&canvas());
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 2);
    reports(&rig);

    rig.game.leave_mesh_world();
    rig.ghost.publish(&RenderRig::repeat());
    rig.render(&canvas());

    assert_eq!(rig.renderer.lock().unwrap().meshes(), 0);
    assert!(reports(&rig).iter().any(|report| report.world_reset));
    rig.ghost.publish(&RenderRig::border_frame(&["minecraft:stone"], true, 2));
    let rebuilt = canvas();
    rig.render(&rebuilt);
    assert_eq!(border_builds(&rebuilt).len(), 1);
    assert_eq!(rig.renderer.lock().unwrap().meshes(), 2);
}

#[test]
fn no_border_draw_when_all_border_slots_culled() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame_slots(&["minecraft:stone"], true, 1, &[0, 1]));
    // every point lands at clip x = 10 with w = 1: beyond the right plane
    let mut clip = [[0.0; 4]; 4];
    clip[3][0] = 10.0;
    clip[3][3] = 1.0;
    let canvas = FakeCanvas { clip_matrix: Some(clip), ..canvas() };

    rig.render(&canvas);

    assert!(draw_ids(&canvas).is_empty());
    assert_eq!(reports(&rig).iter().map(|report| report.border_meshes_drawn).sum::<u32>(), 0);
}

#[test]
fn moved_draws_move_merged_border_without_rebuild() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame_slots(&["minecraft:stone"], true, 1, &[0, 1]));
    let canvas = canvas();
    rig.render(&canvas);
    let last_draw = |canvas: &FakeCanvas| {
        let calls = canvas.calls.borrow();
        let call = calls.iter().rev().find(|call| call.starts_with("draw ")).unwrap().clone();
        let parts: Vec<_> = call.split_whitespace().collect();
        // the border is drawn `GhostBorderMerge::SORT_NUDGE` toward the camera, so the block is the rounded position
        [2, 3, 4].map(|part| parts[part].parse::<f32>().unwrap().round() as i32)
    };
    let before = last_draw(&canvas);

    let mut moved = RenderRig::border_frame_slots(&["minecraft:stone"], true, 1, &[0, 1]);
    moved.jobs.clear();
    moved.palette = None;
    moved.block_entities = None;
    for draw in &mut moved.draws {
        draw.origin = [draw.origin[0] + 3, draw.origin[1], draw.origin[2] - 2];
    }
    rig.ghost.publish(&moved);
    rig.render(&canvas);

    assert_eq!(build_quad_counts(&canvas).len(), 1);
    assert_eq!(last_draw(&canvas), [before[0] + 3, before[1], before[2] - 2]);
}

#[test]
fn draws_that_move_apart_rebuild_merged_border() {
    let rig = RenderRig::new();
    rig.ghost.publish(&RenderRig::border_frame_slots(&["minecraft:stone"], true, 1, &[0, 1]));
    let canvas = canvas();
    rig.render(&canvas);

    let mut apart = RenderRig::border_frame_slots(&["minecraft:stone"], true, 1, &[0, 1]);
    apart.jobs.clear();
    apart.palette = None;
    apart.block_entities = None;
    apart.draws[1].origin[0] += 16;
    rig.ghost.publish(&apart);
    rig.render(&canvas);

    assert_eq!(build_quad_counts(&canvas).len(), 2);
    assert_eq!(canvas.frees.borrow().len(), 1);
}
