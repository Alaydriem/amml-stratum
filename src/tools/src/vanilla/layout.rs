use std::collections::HashMap;

use stratum_core::structs::nbt::NbtTag;

use super::VanillaBlock;

// One palette entry: the block name and its states.
type Entry = (String, Vec<(String, NbtTag)>);

// The cells of the all-blocks sample: one row on z for each block, its cells on x (the default states first, then each
// turned state), one empty cell between two cells on both axes and a ring of empty cells round the whole. The rows are
// cut into bands of the same length that lie side by side on x, as many as make the whole about as wide as it is deep,
// each band as wide as the widest row. Cells sit at
// y 0; the upper half of a door or a tall plant sits above its lower half at y 1, and the head of a bed beside its foot,
// the way its `direction` points (0 south +z, 1 west -x, 2 north -z, 3 east +x).
pub struct VanillaLayout {
    pub size: [usize; 3],
    pub palette: Vec<Entry>,
    // The palette index of each cell, x slowest, then y, then z; -1 for an empty cell.
    pub cells: Vec<i32>,
}

impl VanillaLayout {
    // The cells from one cell to the next on x and on z.
    pub const STEP: usize = 2;
    pub const NONE: i32 = -1;

    // The layout of `blocks`, in their order.
    pub fn of(blocks: &[VanillaBlock]) -> Self {
        let rows: Vec<Vec<Vec<(String, NbtTag)>>> = blocks.iter().map(VanillaBlock::variants).collect();
        let widest = rows.iter().map(Vec::len).max().unwrap_or(0);
        let band_width = (widest * Self::STEP).max(1);
        let bands = Self::bands(blocks.len(), band_width);
        let per_band = blocks.len().div_ceil(bands).max(1);
        let size = [bands * band_width + 1, 2, per_band * Self::STEP + 1];
        let mut layout = Self { size, palette: Vec::new(), cells: vec![Self::NONE; size[0] * size[1] * size[2]] };
        let mut known: HashMap<String, i32> = HashMap::new();
        for (row, (block, variants)) in blocks.iter().zip(rows).enumerate() {
            let z = 1 + (row % per_band) * Self::STEP;
            for (column, states) in variants.into_iter().enumerate() {
                let x = 1 + (row / per_band) * band_width + column * Self::STEP;
                match block.pair_state() {
                    Some(VanillaBlock::UPPER_HALF) => {
                        layout.put(
                            &mut known,
                            [x, 0, z],
                            &block.name,
                            Self::paired(&states, VanillaBlock::UPPER_HALF, 0),
                        );
                        layout.put(
                            &mut known,
                            [x, 1, z],
                            &block.name,
                            Self::paired(&states, VanillaBlock::UPPER_HALF, 1),
                        );
                    }
                    Some(VanillaBlock::HEAD) => {
                        let [hx, hz] = Self::head(&states, [x, z]);
                        layout.put(&mut known, [x, 0, z], &block.name, Self::paired(&states, VanillaBlock::HEAD, 0));
                        layout.put(&mut known, [hx, 0, hz], &block.name, Self::paired(&states, VanillaBlock::HEAD, 1));
                    }
                    _ => layout.put(&mut known, [x, 0, z], &block.name, states),
                }
            }
        }
        layout
    }

    // The number of bands for `rows` rows in bands `band_width` cells wide: the whole is about as wide as it is deep.
    fn bands(rows: usize, band_width: usize) -> usize {
        let mut bands = 1;
        while bands * band_width < rows.div_ceil(bands) * Self::STEP {
            bands += 1;
        }
        bands
    }

    // The palette index of the cell at (x, y, z).
    pub fn cell(&self, x: usize, y: usize, z: usize) -> i32 {
        self.cells.get(Self::index(self.size, x, y, z)).copied().unwrap_or(Self::NONE)
    }

    // X slowest, then Y, then Z, as a structure file holds its cells.
    fn index(size: [usize; 3], x: usize, y: usize, z: usize) -> usize {
        (x * size[1] + y) * size[2] + z
    }

    fn put(&mut self, known: &mut HashMap<String, i32>, at: [usize; 3], name: &str, states: Vec<(String, NbtTag)>) {
        let key = format!("{name}{states:?}");
        let id = *known.entry(key).or_insert_with(|| {
            self.palette.push((name.to_string(), states));
            self.palette.len() as i32 - 1
        });
        let [x, y, z] = at;
        if x < self.size[0] && y < self.size[1] && z < self.size[2] {
            let index = Self::index(self.size, x, y, z);
            self.cells[index] = id;
        }
    }

    // `states` with the pair state `pair` set to `half` (0 the lower half or the foot, 1 the upper half or the head).
    fn paired(states: &[(String, NbtTag)], pair: &str, half: i8) -> Vec<(String, NbtTag)> {
        states
            .iter()
            .map(|(name, tag)| (name.clone(), if name == pair { NbtTag::Byte(half) } else { tag.clone() }))
            .collect()
    }

    // The cell of the head of a bed whose foot is at `foot`, by its `direction` state.
    fn head(states: &[(String, NbtTag)], foot: [usize; 2]) -> [usize; 2] {
        let direction = states.iter().find_map(|(name, tag)| match (name.as_str(), tag) {
            ("direction", NbtTag::Int(direction)) => Some(*direction),
            _ => None,
        });
        let [x, z] = foot;
        match direction.unwrap_or(0) {
            1 => [x - 1, z],
            2 => [x, z - 1],
            3 => [x + 1, z],
            _ => [x, z + 1],
        }
    }
}
