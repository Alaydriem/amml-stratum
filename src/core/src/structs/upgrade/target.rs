use serde::Deserialize;

use super::UpgradeFlatten;

// The name a remapped block gets.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UpgradeTarget {
    NewName(String),
    NewFlattenedName(UpgradeFlatten),
}
