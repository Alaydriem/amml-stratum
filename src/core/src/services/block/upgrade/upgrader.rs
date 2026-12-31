use std::collections::BTreeMap;

use crate::structs::structure::{BlockState, BlockStates, StateValue};
use crate::structs::upgrade::{UpgradeFlatten, UpgradeRemap, UpgradeSchema, UpgradeTarget};

// Turns a block saved by an old game version into the block the current game knows: its name and its states.
pub struct BlockUpgrader {
    // Oldest first.
    schemas: Vec<UpgradeSchema>,
}

type States = BTreeMap<String, StateValue>;

impl BlockUpgrader {
    pub fn new(schemas: Vec<UpgradeSchema>) -> Self {
        Self { schemas }
    }

    // The current form of `block`, which was saved with the block version `version`.
    pub fn upgrade(&self, block: BlockState, version: i32) -> BlockState {
        let mut name = block.name.clone();
        let mut states: States = block.states.iter().map(|(key, value)| (key.to_string(), value.clone())).collect();
        let mut changed = false;
        for (index, schema) in self.schemas.iter().enumerate() {
            if self.applies(index, version) {
                changed |= Self::apply(schema, &mut name, &mut states);
            }
        }
        if changed { BlockState::new(name, BlockStates::new(states.into_iter().collect())) } else { block }
    }

    // The game made some changes without a new block version. A block of such a version may have any of them, so every
    // change of the version is applied; a change that is alone in its version is in the block already.
    fn applies(&self, index: usize, version: i32) -> bool {
        let version_at = |at: usize| self.schemas.get(at).map(UpgradeSchema::version);
        let Some(result) = version_at(index) else { return false };
        let shared = index.checked_sub(1).and_then(version_at) == Some(result) || version_at(index + 1) == Some(result);
        version < result || (version == result && shared)
    }

    // Applies one change; false when it does not touch the block.
    fn apply(schema: &UpgradeSchema, name: &mut String, states: &mut States) -> bool {
        let remaps = schema.remapped_states.get(name.as_str());
        if let Some(remap) = remaps.and_then(|remaps| remaps.iter().find(|remap| Self::matches(remap, states))) {
            (*name, *states) = Self::remapped(remap, name, states);
            return true;
        }

        let old_name = name.clone();
        let mut changed = false;
        if let Some(new_name) = schema.renamed_blocks.get(&old_name) {
            name.clone_from(new_name);
            changed = true;
        } else if let Some(flatten) = schema.flattened_properties.get(&old_name)
            && let Some(new_name) = Self::flattened(flatten, states)
        {
            *name = new_name;
            states.remove(&flatten.flattened_property);
            changed = true;
        }
        for (key, value) in schema.added_properties.get(&old_name).into_iter().flatten() {
            if !states.contains_key(key) {
                states.insert(key.clone(), value.state());
                changed = true;
            }
        }
        for key in schema.removed_properties.get(&old_name).into_iter().flatten() {
            changed |= states.remove(key).is_some();
        }
        changed | Self::change_values(schema, &old_name, states) | Self::rename_states(schema, &old_name, states)
    }

    // Values are listed under the old state name, so this runs before the states are renamed.
    fn change_values(schema: &UpgradeSchema, old_name: &str, states: &mut States) -> bool {
        let mut changed = false;
        for (key, list) in schema.remapped_property_values.get(old_name).into_iter().flatten() {
            let Some(value) = states.get_mut(key) else { continue };
            let mut changes = schema.remapped_property_values_index.get(list).into_iter().flatten();
            if let Some(change) = changes.find(|change| change.old.state() == *value) {
                *value = change.new.state();
                changed = true;
            }
        }
        changed
    }

    fn rename_states(schema: &UpgradeSchema, old_name: &str, states: &mut States) -> bool {
        let mut changed = false;
        for (old_key, new_key) in schema.renamed_properties.get(old_name).into_iter().flatten() {
            if let Some(value) = states.remove(old_key) {
                states.insert(new_key.clone(), value);
                changed = true;
            }
        }
        changed
    }

    fn matches(remap: &UpgradeRemap, states: &States) -> bool {
        remap.old_state.iter().flatten().all(|(key, value)| states.get(key) == Some(&value.state()))
    }

    fn remapped(remap: &UpgradeRemap, name: &str, states: &States) -> (String, States) {
        let new_name = match &remap.target {
            UpgradeTarget::NewName(new_name) => new_name.clone(),
            UpgradeTarget::NewFlattenedName(flatten) => {
                Self::flattened(flatten, states).unwrap_or_else(|| name.to_string())
            }
        };
        let mut new_states: States =
            remap.new_state.iter().flatten().map(|(key, value)| (key.clone(), value.state())).collect();
        for key in &remap.copied_state {
            if let Some(value) = states.get(key) {
                new_states.insert(key.clone(), value.clone());
            }
        }
        (new_name, new_states)
    }

    // The name with the value of the flattened state in it; None when the block does not have the state.
    fn flattened(flatten: &UpgradeFlatten, states: &States) -> Option<String> {
        let value = match states.get(&flatten.flattened_property)? {
            StateValue::Bool(value) => i32::from(*value).to_string(),
            StateValue::Int(value) => value.to_string(),
            StateValue::Text(value) => value.clone(),
        };
        let value = flatten.flattened_value_remaps.get(&value).unwrap_or(&value);
        Some(format!("{}{value}{}", flatten.prefix, flatten.suffix))
    }
}
