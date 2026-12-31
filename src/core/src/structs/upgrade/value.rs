use serde::Deserialize;

use crate::structs::structure::StateValue;

// A typed state value of the upgrade data.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpgradeValue {
    Byte(i8),
    Int(i32),
    String(String),
}

impl UpgradeValue {
    // The value as the structure parser reads it: a byte of 0 or 1 is a boolean, any other byte an int.
    pub fn state(&self) -> StateValue {
        match self {
            Self::Byte(0) => StateValue::Bool(false),
            Self::Byte(1) => StateValue::Bool(true),
            Self::Byte(value) => StateValue::Int(i32::from(*value)),
            Self::Int(value) => StateValue::Int(*value),
            Self::String(value) => StateValue::Text(value.clone()),
        }
    }
}
