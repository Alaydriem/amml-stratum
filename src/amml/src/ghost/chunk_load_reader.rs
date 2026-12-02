use amml_api::{BlockSource, ChunkLoad};

/// Reads whether the chunks under a ghost job's padded box are loaded. It only reads game state; core decides what a
/// part with an unloaded chunk does.
pub struct ChunkLoadReader;

impl ChunkLoadReader {
    /// True when every chunk the inner box of a part at `origin` with `dims` cells touches is `Loaded`: the cells
    /// the mesher compares with the world, without the padding. A chunk the game has not made, or one that is not
    /// fully loaded, gives false; a chunk whose state the loader refuses to read counts as loaded.
    pub fn loaded(source: &BlockSource<'_>, origin: [i32; 3], dims: [u32; 3]) -> bool {
        let first = [origin[0] >> 4, origin[2] >> 4];
        let last = [
            origin[0].saturating_add(i32::try_from(dims[0]).unwrap_or(i32::MAX)).saturating_sub(1) >> 4,
            origin[2].saturating_add(i32::try_from(dims[2]).unwrap_or(i32::MAX)).saturating_sub(1) >> 4,
        ];
        for x in first[0]..=last[0] {
            for z in first[1]..=last[1] {
                let Some(chunk) = source.chunk(x, z) else { return false };
                if chunk.load_state().is_some_and(|state| state != ChunkLoad::Loaded) {
                    return false;
                }
            }
        }
        true
    }
}
