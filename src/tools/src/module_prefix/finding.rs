use std::path::PathBuf;

// One violation of the module layout rule. Paths are relative to the scan root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModulePrefixFinding {
    // Two or more members of one directory share the token before the first underscore.
    Group { dir: PathBuf, token: String, members: Vec<String> },
    // A file whose stem starts with the name of its own directory.
    Redundant { file: PathBuf },
}

impl ModulePrefixFinding {
    // The path the finding is about, used to order findings.
    pub fn path(&self) -> &PathBuf {
        match self {
            Self::Group { dir, .. } => dir,
            Self::Redundant { file } => file,
        }
    }
}
