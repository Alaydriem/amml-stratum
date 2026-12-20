use super::{VanillaBlock, VanillaState, VanillaValue};

// Reads the block list of `data/vanilla-blocks.txt`: one block a line, `<name> <state>=<b|i|s>:<value>,<value> ...`, a
// `#` line is a comment and a blank line is left out.
pub struct VanillaBlocks;

impl VanillaBlocks {
    // The list that ships with the tools.
    pub const BUNDLED: &'static str = include_str!("../../data/vanilla-blocks.txt");

    // The blocks of the bundled list.
    pub fn bundled() -> Result<Vec<VanillaBlock>, String> {
        Self::parse(Self::BUNDLED)
    }

    // The blocks of `text`; the error names the first line that is not a block.
    pub fn parse(text: &str) -> Result<Vec<VanillaBlock>, String> {
        let mut blocks = Vec::new();
        for (number, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut words = line.split_whitespace();
            let name = words.next().unwrap_or_default().to_string();
            let states = words
                .map(Self::state)
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| format!("line {}: not a block: {line}", number + 1))?;
            blocks.push(VanillaBlock::new(name, states));
        }
        Ok(blocks)
    }

    // One `<state>=<type>:<values>` word.
    fn state(word: &str) -> Option<VanillaState> {
        let (name, typed) = word.split_once('=')?;
        let (kind, values) = typed.split_once(':')?;
        let values = values
            .split(',')
            .map(|value| match kind {
                "b" => value.parse::<i8>().ok().filter(|byte| *byte == 0 || *byte == 1).map(VanillaValue::Byte),
                "i" => value.parse::<i32>().ok().map(VanillaValue::Int),
                "s" => Some(VanillaValue::Text(value.to_string())),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        (!name.is_empty() && !values.is_empty()).then(|| VanillaState::new(name.to_string(), values))
    }
}
