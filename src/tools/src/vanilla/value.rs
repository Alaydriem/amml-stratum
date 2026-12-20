use stratum_core::structs::nbt::NbtTag;

// One value of a block state, as a structure file stores it: a byte for a bool state, an int, or a string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VanillaValue {
    Byte(i8),
    Int(i32),
    Text(String),
}

impl VanillaValue {
    // The tag a structure palette entry holds for this value.
    pub fn tag(&self) -> NbtTag {
        match self {
            Self::Byte(value) => NbtTag::Byte(*value),
            Self::Int(value) => NbtTag::Int(*value),
            Self::Text(value) => NbtTag::String(value.clone()),
        }
    }
}
