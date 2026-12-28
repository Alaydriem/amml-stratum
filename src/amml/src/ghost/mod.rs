//! The ghost in the world render: the renderer that takes core's frames, builds the mesh slots with the loader's block
//! mesher and draws them, the palette's block handles, the mini ghost groups it builds into, and the block entity ghosts
//! of the slots in view.

pub mod actor;
pub mod block_resolver;
pub mod cell_state_map;
pub mod chunk_load_reader;
pub mod group_tracker;
pub mod open_group;
pub mod renderer;
pub mod skull_pose_map;

pub use actor::{BlockActorCell, BlockActorIndex, BlockActorKey, BlockActorPool};
pub use block_resolver::BlockResolver;
pub use cell_state_map::CellStateMap;
pub use chunk_load_reader::ChunkLoadReader;
pub use group_tracker::GroupTracker;
pub use open_group::OpenGroup;
pub use renderer::GhostRenderer;
pub use skull_pose_map::SkullPoseMap;
