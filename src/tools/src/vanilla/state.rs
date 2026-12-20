use super::VanillaValue;

// One state of a block and the values it takes; the first value is the default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VanillaState {
    pub name: String,
    pub values: Vec<VanillaValue>,
}

impl VanillaState {
    pub fn new(name: String, values: Vec<VanillaValue>) -> Self {
        Self { name, values }
    }
}
