// Decides when the merged border meshes are built again: when a slot's border quads changed, or when the listed border
// slots of a frame are not the last merge's slots at the same relative places. A list that only moved as one keeps
// its meshes, which then draw at the new anchor.
//
// Bound: the list holds at most `capacity` entries, the slot capacity the renderer sizes it to; listed slots past it
// are not kept, and the set is built again every frame while there are more.
pub struct GhostBorderListing {
    capacity: usize,
    // the listed border slots of the last merge, in draw order, each with its base relative to the first one's
    listed: Vec<(u32, [i32; 3])>,
    // the merged meshes no longer match the slots' border quads or the listed set
    dirty: bool,
}

impl GhostBorderListing {
    pub fn new() -> Self {
        Self { capacity: 0, listed: Vec::new(), dirty: true }
    }

    // Sizes the list to `capacity` slots and marks the set to be built again.
    pub fn resize(&mut self, capacity: usize) {
        self.capacity = capacity;
        self.listed = Vec::with_capacity(capacity);
        self.dirty = true;
    }

    // A slot's border quads changed, or the merged meshes were freed.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    // `listed`: `(slot, base)` of each listed border slot of this frame, in draw order, `base` the world block of
    // the slot's padded grid corner. Gives `Some(first base)` when the merged meshes still match: they draw there.
    // Gives None when the set must be built again; the list of this frame is then kept and the mark cleared.
    pub fn check(&mut self, listed: impl Iterator<Item = (u32, [i32; 3])> + Clone) -> Option<[i32; 3]> {
        if !self.dirty {
            let mut count = 0;
            let mut first = [0; 3];
            let mut same = true;
            for (slot, base) in listed.clone() {
                if count == 0 {
                    first = base;
                }
                let relative = std::array::from_fn(|axis| base[axis] - first[axis]);
                if self.listed.get(count) != Some(&(slot, relative)) {
                    same = false;
                    break;
                }
                count += 1;
            }
            if same && count == self.listed.len() {
                return Some(first);
            }
        }
        self.dirty = false;
        self.listed.clear();
        let mut first = None;
        for (slot, base) in listed {
            if self.listed.len() >= self.capacity {
                self.dirty = true;
                break;
            }
            let first = *first.get_or_insert(base);
            self.listed.push((slot, std::array::from_fn(|axis| base[axis] - first[axis])));
        }
        None
    }

    // The merged meshes could not be built. A refusal the loader can lift (the world is not ready) is tried again on
    // the next frame; any other keeps the set empty until the slots or the list change.
    pub fn refused(&mut self, transient: bool) {
        self.dirty = transient;
    }

    // The listed border slots of the last merge.
    pub fn len(&self) -> usize {
        self.listed.len()
    }

    pub fn is_empty(&self) -> bool {
        self.listed.is_empty()
    }
}

impl Default for GhostBorderListing {
    fn default() -> Self {
        Self::new()
    }
}
