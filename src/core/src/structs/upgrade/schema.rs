use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;

use super::{UpgradeFlatten, UpgradeRemap, UpgradeValue, UpgradeValueChange};

// What one game version changed in the blocks. Every map is keyed by the block name before the change, and the
// property maps by the state name before the change.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UpgradeSchema {
    max_version_major: u8,
    max_version_minor: u8,
    max_version_patch: u8,
    max_version_revision: u8,
    #[serde(rename = "renamedIds")]
    pub renamed_blocks: HashMap<String, String>,
    pub added_properties: HashMap<String, BTreeMap<String, UpgradeValue>>,
    pub removed_properties: HashMap<String, Vec<String>>,
    pub renamed_properties: HashMap<String, BTreeMap<String, String>>,
    // Per state, a key of `remapped_property_values_index`.
    pub remapped_property_values: HashMap<String, BTreeMap<String, String>>,
    pub remapped_property_values_index: HashMap<String, Vec<UpgradeValueChange>>,
    pub flattened_properties: HashMap<String, UpgradeFlatten>,
    // The first entry that matches wins.
    pub remapped_states: HashMap<String, Vec<UpgradeRemap>>,
}

impl UpgradeSchema {
    // The block version the change leads to, packed as the game packs it.
    pub fn version(&self) -> i32 {
        i32::from_be_bytes([
            self.max_version_major,
            self.max_version_minor,
            self.max_version_patch,
            self.max_version_revision,
        ])
    }
}
