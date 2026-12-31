use std::collections::BTreeMap;

use serde::Deserialize;

use super::{UpgradeTarget, UpgradeValue};

// A block that is replaced as a whole when it has every state of `old_state`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpgradeRemap {
    pub old_state: Option<BTreeMap<String, UpgradeValue>>,
    #[serde(flatten)]
    pub target: UpgradeTarget,
    pub new_state: Option<BTreeMap<String, UpgradeValue>>,
    // States kept from the old block.
    #[serde(default)]
    pub copied_state: Vec<String>,
}
