use std::collections::HashMap;

use serde::Deserialize;

// A state that moved into the block name: the new name is the prefix, the value and the suffix.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpgradeFlatten {
    pub prefix: String,
    pub flattened_property: String,
    pub suffix: String,
    // The text a value has in the name, where it is not the value itself.
    #[serde(default)]
    pub flattened_value_remaps: HashMap<String, String>,
}
