pub mod id;
pub mod kind;
pub mod order;

pub use id::ProjectId;
pub use kind::ProjectKind;
pub use order::ProjectOrder;

use crate::structs::material::GatheredItem;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub name: String,
    pub kind: ProjectKind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gathered: Vec<GatheredItem>,
}
