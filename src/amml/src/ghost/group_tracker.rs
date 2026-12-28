use amml_api::MeshGroup;
use stratum_core::services::GhostScheduler;
use stratum_core::structs::ghost::{GhostJob, GhostJobMode};

use crate::ghost::OpenGroup;
use crate::types::GroupStep;

/// The mini ghost groups being built, at most one for each slot; and per slot the group build serial and bytes of the
/// group it finished last. A group dropped here is discarded by the loader.
///
/// Bound: at most `GhostScheduler::MAX_BUILDING_GROUPS` open groups, the oldest dropped for a new one, each one's size
/// held by core's group cell limit; the per-slot records are sized with the slot table.
pub struct GroupTracker {
    open: Vec<OpenGroup>,
    finished: Vec<Option<u32>>,
    finished_bytes: Vec<u64>,
}

impl GroupTracker {
    pub fn new() -> Self {
        Self {
            open: Vec::with_capacity(GhostScheduler::MAX_BUILDING_GROUPS),
            finished: Vec::new(),
            finished_bytes: Vec::new(),
        }
    }

    /// Sized with the slot table; holds nothing after.
    pub fn resize(&mut self, slots: usize) {
        self.open.clear();
        self.finished.clear();
        self.finished.resize(slots, None);
        self.finished_bytes.clear();
        self.finished_bytes.resize(slots, 0);
    }

    pub fn step(&self, job: &GhostJob) -> GroupStep {
        if let Some(open) = self.open.iter().find(|open| open.slot == job.slot && open.serial == job.group_serial) {
            return match job.group_index.cmp(&open.next) {
                std::cmp::Ordering::Equal => GroupStep::Apply,
                std::cmp::Ordering::Less => GroupStep::Repeat,
                std::cmp::Ordering::Greater => GroupStep::Ignore,
            };
        }
        let finished = self.finished.get(job.slot as usize).copied().flatten();
        if job.mode == GhostJobMode::Finish && finished == Some(job.group_serial) {
            return GroupStep::RepeatFinish;
        }
        if job.group_index == 0 { GroupStep::Apply } else { GroupStep::Ignore }
    }

    /// Whether a group build is open.
    pub fn is_open(&self) -> bool {
        !self.open.is_empty()
    }

    /// `group` for the job's slot and group build, in place of any other of that slot; the job is at index 0.
    pub fn start(&mut self, job: &GhostJob, group: MeshGroup) {
        self.drop_build(job.slot);
        if self.open.len() >= GhostScheduler::MAX_BUILDING_GROUPS {
            self.open.remove(0);
        }
        self.open.push(OpenGroup { group, slot: job.slot, serial: job.group_serial, next: 0, bytes: 0 });
    }

    /// The open group of `slot`, for an append.
    pub fn group_mut(&mut self, slot: u32) -> Option<&mut MeshGroup> {
        self.open.iter_mut().find(|open| open.slot == slot).map(|open| &mut open.group)
    }

    /// An append went into the open group of `slot`, counted at `bytes`; the next index is due.
    pub fn appended(&mut self, slot: u32, bytes: u64) {
        if let Some(open) = self.open.iter_mut().find(|open| open.slot == slot) {
            open.next += 1;
            open.bytes += bytes;
        }
    }

    /// The bytes counted for the open group of `slot`.
    pub fn bytes(&self, slot: u32) -> u64 {
        self.open.iter().find(|open| open.slot == slot).map_or(0, |open| open.bytes)
    }

    /// The open group of `slot`, for its finish; the tracker holds it no more.
    pub fn take(&mut self, slot: u32) -> Option<MeshGroup> {
        let index = self.open.iter().position(|open| open.slot == slot)?;
        Some(self.open.remove(index).group)
    }

    /// Records the slot's finished group with what its mesh holds.
    pub fn finish(&mut self, slot: u32, serial: u32, bytes: u64) {
        self.drop_build(slot);
        let index = slot as usize;
        if index < self.finished.len() {
            self.finished[index] = Some(serial);
            self.finished_bytes[index] = bytes;
        }
    }

    pub fn finished_bytes(&self, slot: u32) -> u64 {
        self.finished_bytes.get(slot as usize).copied().unwrap_or(0)
    }

    /// Drops the open group of `slot`.
    pub fn drop_build(&mut self, slot: u32) {
        self.open.retain(|open| open.slot != slot);
    }

    /// Drops the open group of `slot` and the slot's finished record.
    pub fn free(&mut self, slot: u32) {
        self.drop_build(slot);
        let index = slot as usize;
        if index < self.finished.len() {
            self.finished[index] = None;
            self.finished_bytes[index] = 0;
        }
    }

    /// Drops every open group and every finished record.
    pub fn clear(&mut self) {
        self.open.clear();
        self.finished.fill(None);
        self.finished_bytes.fill(0);
    }
}

impl Default for GroupTracker {
    fn default() -> Self {
        Self::new()
    }
}
