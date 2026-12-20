use stratum_core::structs::nbt::NbtTag;

use super::{VanillaState, VanillaValue};

// One block of the game with its states, and the cells a render test gives it: the default states, then one cell for
// each other value of each state that turns or opens the block, every other state at its default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VanillaBlock {
    pub name: String,
    pub states: Vec<VanillaState>,
}

impl VanillaBlock {
    // The states that turn, flip, open or hang a block: each of their values gets a cell of its own.
    pub const TURNING: [&'static str; 18] = [
        "minecraft:cardinal_direction",
        "minecraft:facing_direction",
        "facing_direction",
        "direction",
        "weirdo_direction",
        "pillar_axis",
        "minecraft:block_face",
        "minecraft:vertical_half",
        "minecraft:corner",
        "upside_down_bit",
        "open_bit",
        "door_hinge_bit",
        "attachment",
        "hanging",
        "rail_direction",
        "torch_facing_direction",
        "orientation",
        "lever_direction",
    ];
    // A turning state with many values; every `SPARSE_STEP`th value gets a cell.
    pub const SPARSE: &'static str = "ground_sign_direction";
    pub const SPARSE_STEP: usize = 4;
    // The state that tells the lower half of a two-block block (a door, a tall plant) from its upper half.
    pub const UPPER_HALF: &'static str = "upper_block_bit";
    // The state that tells the foot of a bed from its head.
    pub const HEAD: &'static str = "head_piece_bit";

    pub fn new(name: String, states: Vec<VanillaState>) -> Self {
        Self { name, states }
    }

    // The states of each cell of the block: the default states first, then the turned ones. Every list names every
    // state of the block.
    pub fn variants(&self) -> Vec<Vec<(String, NbtTag)>> {
        let mut variants = vec![self.with(None)];
        for (index, state) in self.states.iter().enumerate() {
            let step = if state.name == Self::SPARSE {
                Self::SPARSE_STEP
            } else if Self::TURNING.contains(&state.name.as_str()) {
                1
            } else {
                continue;
            };
            for value in state.values.iter().skip(1).step_by(step) {
                variants.push(self.with(Some((index, value))));
            }
        }
        variants
    }

    // Whether the block is drawn as two blocks: `UPPER_HALF` or `HEAD`.
    pub fn pair_state(&self) -> Option<&'static str> {
        [Self::UPPER_HALF, Self::HEAD].into_iter().find(|pair| self.states.iter().any(|state| state.name == *pair))
    }

    // Every state at its default, but the state at index `turned.0`, which takes `turned.1`.
    fn with(&self, turned: Option<(usize, &VanillaValue)>) -> Vec<(String, NbtTag)> {
        self.states
            .iter()
            .enumerate()
            .filter_map(|(index, state)| {
                let value = match turned {
                    Some((at, value)) if at == index => Some(value),
                    _ => state.values.first(),
                }?;
                Some((state.name.clone(), value.tag()))
            })
            .collect()
    }
}
