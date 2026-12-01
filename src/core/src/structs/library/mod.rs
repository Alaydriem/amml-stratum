// The file name follows the type, as the layout rules require.
#[allow(clippy::module_inception)]
pub mod library;
pub mod name_limit;
pub mod new_structure;
pub mod project;
pub mod structure;

pub use library::Library;
pub use name_limit::NameLimit;
pub use new_structure::NewStructure;
pub use project::{Project, ProjectId, ProjectKind, ProjectOrder};
pub use structure::{StructureEntry, StructureId};
