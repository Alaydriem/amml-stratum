use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use alaydriem_stratum::ghost::ChunkLoadReader;
use amml_api::amml_abi::ClientTick;
use amml_api::testing::{FakeChunk, FakeClient, FakeGame, FakeWorld};
use amml_api::{Area, ChunkLoad, HookOrder};

// whether the reader finds the padded box of a part loaded in a fake world that holds `chunks`
fn loaded(chunks: &[((i32, i32), ChunkLoad)], origin: [i32; 3], dims: [u32; 3]) -> bool {
    let game = FakeGame::new();
    game.offer::<ClientTick>();
    for area in [Area::CLIENT_READ, Area::ACTOR_READ.at(4), Area::WORLD_CHUNK_READ] {
        game.offer_area(area);
    }
    game.open_gate();
    game.set_epoch(1);
    let mut world = FakeWorld::default();
    for (position, load) in chunks {
        world.chunks.insert(*position, FakeChunk::new(*load));
    }
    game.set_client(FakeClient { local_player: true, world_active: true, world: Some(world), ..FakeClient::default() });
    let answer = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&answer);
    let _listener = game
        .ctx()
        .events()
        .listen::<ClientTick>(HookOrder::READ_AFTER_WRITERS, move |_, at| {
            let source = at.client().and_then(|client| client.local_player()).and_then(|player| player.block_source());
            seen.store(source.is_some_and(|source| ChunkLoadReader::loaded(&source, origin, dims)), Ordering::SeqCst);
        })
        .unwrap();
    game.raise_with_client(&mut ClientTick { header: FakeGame::header::<ClientTick>() });
    answer.load(Ordering::SeqCst)
}

#[test]
fn a_chunk_aligned_part_reads_only_its_own_chunk() {
    let chunks = [((0, 0), ChunkLoad::Loaded)];

    assert!(loaded(&chunks, [0, 64, 0], [16, 16, 16]));
}

#[test]
fn a_part_across_a_chunk_edge_needs_both_chunks() {
    let one = [((0, 0), ChunkLoad::Loaded)];
    let both = [((0, 0), ChunkLoad::Loaded), ((1, 0), ChunkLoad::Loaded)];

    assert!(!loaded(&one, [8, 64, 0], [16, 16, 16]));
    assert!(loaded(&both, [8, 64, 0], [16, 16, 16]));
}

#[test]
fn one_chunk_that_is_not_fully_loaded_makes_the_part_not_loaded() {
    for state in [ChunkLoad::NotLoaded, ChunkLoad::TopPlaceholder] {
        let chunks = [((0, 0), ChunkLoad::Loaded), ((1, 0), state)];
        assert!(!loaded(&chunks, [8, 64, 0], [16, 16, 16]), "{state:?}");
    }
}

#[test]
fn a_chunk_the_game_has_not_made_makes_the_part_not_loaded() {
    assert!(!loaded(&[((1, 1), ChunkLoad::Loaded)], [0, 64, 0], [16, 16, 16]));
}

#[test]
fn the_padding_does_not_reach_into_the_chunks_beside_a_part() {
    let chunks = [((0, 0), ChunkLoad::Loaded)];

    assert!(loaded(&chunks, [0, 64, 5], [1, 1, 1]));
    assert!(loaded(&chunks, [15, 64, 5], [1, 1, 1]));
}

#[test]
fn a_part_at_negative_coordinates_reads_the_chunks_below_zero() {
    let aligned = [((-1, -1), ChunkLoad::Loaded)];
    let across = [((-1, -1), ChunkLoad::Loaded), ((0, -1), ChunkLoad::Loaded)];

    assert!(loaded(&aligned, [-16, 64, -16], [16, 16, 16]));
    assert!(!loaded(&aligned, [-8, 64, -16], [16, 16, 16]));
    assert!(loaded(&across, [-8, 64, -16], [16, 16, 16]));
}
