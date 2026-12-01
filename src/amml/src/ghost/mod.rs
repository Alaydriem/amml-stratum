//! The ghost in the world render: the renderer that takes core's frames, builds the mesh slots with the loader's block
//! mesher and draws them, the palette's block handles, the mini ghost group it builds into, and the block entity ghosts
//! of the slots in view.

pub mod actor;
pub mod block_resolver;
pub mod group_tracker;
pub mod renderer;
pub mod skull_pose_map;

pub use actor::{BlockActorCell, BlockActorIndex, BlockActorKey, BlockActorPool};
pub use block_resolver::BlockResolver;
pub use group_tracker::GroupTracker;
pub use renderer::GhostRenderer;
pub use skull_pose_map::SkullPoseMap;
