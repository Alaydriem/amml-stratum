use amml_api::MeshGroup;

/// One mini ghost group being built: the loader's open `MeshGroup` that the Append jobs applied so far went into, the
/// job identity it belongs to (slot, group build serial, next index) and the bytes counted for it.
pub struct OpenGroup {
    pub group: MeshGroup,
    pub slot: u32,
    pub serial: u32,
    pub next: u32,
    pub bytes: u64,
}
