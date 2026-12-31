use serde::Deserialize;

use super::UpgradeValue;

// One state value and the value that replaces it.
#[derive(Debug, Clone, Deserialize)]
pub struct UpgradeValueChange {
    pub old: UpgradeValue,
    pub new: UpgradeValue,
}
