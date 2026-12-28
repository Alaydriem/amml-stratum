use std::sync::{Arc, Mutex};

use alaydriem_stratum::ghost::GhostRenderer;
use alaydriem_stratum::services::SharedGhost;
use amml_api::amml_abi::{BlockEntityPass, WorldRendered};
use amml_api::testing::{FakeCanvas, FakeClient, FakeGame};
use amml_api::{BlockEntityCamera, BlockHandle, HookOrder, Listener};
use stratum_core::structs::ghost::{
    GhostBlockEntity, GhostBlockEntityTable, GhostDraw, GhostFrame, GhostJob, GhostPalette, SectionKey, SectionPart,
};
use stratum_core::structs::marker::Rotation;
use stratum_core::structs::structure::{BlockState, BlockStates};

use super::StratumRig;

// a ghost renderer driven by a fake game's world render and block entity pass, fed from a `SharedGhost` the test
// publishes frames into
pub struct RenderRig {
    pub game: FakeGame,
    pub ghost: Arc<SharedGhost>,
    pub renderer: Arc<Mutex<GhostRenderer>>,
    pub drawn: Arc<Mutex<Vec<u32>>>,
    _listeners: Vec<Listener>,
}

impl RenderRig {
    pub const CHEST: u64 = 10;
    pub const SKULL: u64 = 11;
    pub const ORIGIN: [i32; 3] = [5, 64, 5];
    pub const BORDER_DIMS: [u32; 3] = [7, 7, 7];
    // the padded grid of `BORDER_DIMS`
    pub const BORDER_CELLS: usize = 9 * 9 * 9;
    // the padded cell (4, 4, 4)
    pub const BORDER_BLOCK_CELL: usize = (4 * 9 + 4) * 9 + 4;

    // a loader that serves cell states and a renderer that draws the border
    pub fn new() -> Self {
        Self::with(FakeGame::new(), true, false)
    }

    // as `new`, with a renderer that asks the mesher for the client block pipeline's geometry
    pub fn with_pipeline_blocks() -> Self {
        Self::with(FakeGame::new(), true, true)
    }

    // a loader that serves cell states and a renderer built with `border`
    pub fn with_border(border: bool) -> Self {
        Self::with(FakeGame::new(), border, false)
    }

    // a loader whose render table has no cell states and a renderer that asks for the border
    pub fn without_cell_states() -> Self {
        Self::with(FakeGame::with_v6_render(), true, false)
    }

    fn with(game: FakeGame, border: bool, pipeline_blocks: bool) -> Self {
        game.offer::<WorldRendered>();
        game.offer::<BlockEntityPass>();
        for area in StratumRig::areas() {
            game.offer_area(area);
        }
        game.open_gate();
        game.set_epoch(1);
        let mut world = StratumRig::world();
        world.states.insert(("minecraft:chest".to_string(), Vec::new()), BlockHandle::for_test(Self::CHEST));
        world.states.insert(("minecraft:skeleton_skull".to_string(), Vec::new()), BlockHandle::for_test(Self::SKULL));
        game.set_client(FakeClient {
            local_player: true,
            world_active: true,
            world: Some(world),
            ..FakeClient::default()
        });
        game.set_block_entity_kind(BlockHandle::for_test(Self::CHEST), "chest");
        game.set_block_entity_kind(BlockHandle::for_test(Self::SKULL), "skull");
        let ghost = SharedGhost::new_shared();
        let renderer = Arc::new(Mutex::new(GhostRenderer::new(true, border, true, pipeline_blocks)));
        let drawn = Arc::new(Mutex::new(Vec::new()));
        let ctx = game.ctx();
        let (frame_ghost, frame_renderer) = (Arc::clone(&ghost), Arc::clone(&renderer));
        let world_rendered = ctx
            .events()
            .listen::<WorldRendered>(HookOrder::READ_AFTER_WRITERS, move |event, at| {
                let (blocks, entities) = (ctx.blocks(), ctx.block_entities());
                let client = at.client();
                frame_renderer.lock().unwrap().frame(
                    event,
                    at.epoch.0,
                    &blocks,
                    &entities,
                    client.as_ref(),
                    &frame_ghost,
                );
            })
            .unwrap();
        let (pass_renderer, pass_drawn) = (Arc::clone(&renderer), Arc::clone(&drawn));
        let pass = ctx
            .events()
            .listen::<BlockEntityPass>(HookOrder::READ_AFTER_WRITERS, move |event, at| {
                let count = pass_renderer.lock().unwrap().block_entity_pass(event, at.epoch.0, &ctx.block_entities());
                pass_drawn.lock().unwrap().push(count);
            })
            .unwrap();
        Self { game, ghost, renderer, drawn, _listeners: vec![world_rendered, pass] }
    }

    pub fn state(name: &str) -> BlockState {
        BlockState::new(name.to_string(), BlockStates::default())
    }

    // a frame of generation 1 in world epoch 1 with `palette`, one Replace job of one cell of palette id 0 at
    // `ORIGIN` in slot 0, holding `entities`, and the draw of slot 0
    pub fn frame(palette: &[&str], entities: Vec<GhostBlockEntity>) -> GhostFrame {
        let key = SectionKey { x: 0, y: 4, z: 0, layer: None, part: SectionPart::Whole };
        let mut job = GhostJob::new(key);
        job.origin = Self::ORIGIN;
        job.dims = [1, 1, 1];
        job.cells = vec![u16::MAX; 27];
        job.cells[13] = 0;
        job.slot_size = [1, 1, 1];
        job.block_entities = entities;
        let mut ghost_palette = GhostPalette::new();
        ghost_palette.entries = palette.iter().map(|name| Self::state(name)).collect();
        GhostFrame {
            generation: 1,
            world_epoch: 1,
            in_world: true,
            slot_capacity: 4,
            draws: vec![GhostDraw { slot: 0, origin: Self::ORIGIN, offset: [0; 3], scale: 1.0, turn: Rotation::R0 }],
            jobs: vec![job],
            palette: Some(Arc::new(ghost_palette)),
            block_entities: Some(Arc::new(GhostBlockEntityTable::new(Vec::new()))),
            ..GhostFrame::new()
        }
    }

    // `ORIGIN`'s slot 0 holds one job of a 7 x 7 x 7 part that asks for a border. The fake loader gives each cell the
    // state byte of its index, so the padded cells 257, 258 and 259 are matching, empty and wrong, and so are 514 and
    // 515 (empty and wrong). With `block` the cell in the middle holds block 0, so the block mesh has six quads.
    pub fn border_frame(palette: &[&str], block: bool, serial: u32) -> GhostFrame {
        let mut frame = Self::frame(palette, Vec::new());
        let job = &mut frame.jobs[0];
        job.serial = serial;
        job.border = true;
        job.dims = Self::BORDER_DIMS;
        job.slot_size = Self::BORDER_DIMS;
        job.cells = vec![u16::MAX; Self::BORDER_CELLS];
        if block {
            job.cells[Self::BORDER_BLOCK_CELL] = 0;
        }
        frame
    }

    // `border_frame` for each of `slots`, each slot's part 16 blocks along X from the one before; slot 0 sits at
    // `ORIGIN`
    pub fn border_frame_slots(palette: &[&str], block: bool, serial: u32, slots: &[u32]) -> GhostFrame {
        let mut frame = Self::border_frame(palette, block, serial);
        let template = frame.jobs[0].clone();
        frame.jobs.clear();
        frame.draws.clear();
        for slot in slots {
            let mut origin = Self::ORIGIN;
            origin[0] += 16 * *slot as i32;
            let mut job = template.clone();
            job.slot = *slot;
            job.origin = origin;
            frame.jobs.push(job);
            frame.draws.push(GhostDraw { slot: *slot, origin, offset: [0; 3], scale: 1.0, turn: Rotation::R0 });
        }
        frame
    }

    // the same slot with a job that asks for no border
    pub fn plain_frame(palette: &[&str], serial: u32) -> GhostFrame {
        let mut frame = Self::border_frame(palette, true, serial);
        frame.jobs[0].border = false;
        frame
    }

    // the same build again with no job: the draws only
    pub fn repeat() -> GhostFrame {
        GhostFrame {
            generation: 1,
            world_epoch: 1,
            in_world: true,
            slot_capacity: 4,
            draws: vec![GhostDraw { slot: 0, origin: Self::ORIGIN, offset: [0; 3], scale: 1.0, turn: Rotation::R0 }],
            ..GhostFrame::new()
        }
    }

    pub fn render(&self, canvas: &FakeCanvas) {
        self.game.raise_world_rendered(canvas);
    }

    pub fn pass(&self, camera: BlockEntityCamera) -> u32 {
        self.game.raise_block_entity_pass(camera);
        self.drawn.lock().unwrap().last().copied().unwrap_or(0)
    }
}
