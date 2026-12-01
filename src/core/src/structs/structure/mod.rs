pub mod block;
pub mod size;
pub mod sparse_layer;
pub mod state_value;
// The file name follows the type, as the layout rules require.
#[allow(clippy::module_inception)]
pub mod structure;

pub use block::{BlockEntities, BlockLayer, BlockState, BlockStates};
pub use size::StructureSize;
pub use sparse_layer::SparseLayer;
pub use state_value::StateValue;
pub use structure::Structure;
