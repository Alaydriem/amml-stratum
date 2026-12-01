use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use super::finding::ModulePrefixFinding;

// Finds flat prefixed module files that belong in a domain sub-directory.
pub struct ModulePrefixScanner {
    root: PathBuf,
    skip: Vec<PathBuf>,
}

impl ModulePrefixScanner {
    // File stems that never count as a module member.
    const RESERVED_STEMS: [&'static str; 4] = ["mod", "lib", "main", "integration"];

    // `skip` holds paths relative to `root`, each a file or a directory.
    pub fn new(root: PathBuf, skip: Vec<PathBuf>) -> Self {
        Self { root, skip }
    }

    // Findings sorted by path.
    pub fn scan(&self) -> io::Result<Vec<ModulePrefixFinding>> {
        let mut findings = Vec::new();
        self.scan_dir(Path::new(""), &mut findings)?;
        findings.sort_by(|a, b| a.path().cmp(b.path()));
        Ok(findings)
    }

    fn scan_dir(&self, rel: &Path, findings: &mut Vec<ModulePrefixFinding>) -> io::Result<()> {
        let dir_name = rel.file_name().or_else(|| self.root.file_name()).and_then(|name| name.to_str()).unwrap_or("");
        let redundant_prefix = format!("{dir_name}_");
        let mut members: Vec<String> = Vec::new();
        let mut children: Vec<PathBuf> = Vec::new();

        for entry in std::fs::read_dir(self.root.join(rel))? {
            let entry = entry?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            let entry_rel = rel.join(name);
            if self.skip.contains(&entry_rel) {
                continue;
            }
            if entry.file_type()?.is_dir() {
                members.push(name.to_string());
                children.push(entry_rel);
                continue;
            }
            let Some(stem) = name.strip_suffix(".rs") else {
                continue;
            };
            if Self::RESERVED_STEMS.contains(&stem) {
                continue;
            }
            if !dir_name.is_empty() && stem.starts_with(&redundant_prefix) {
                findings.push(ModulePrefixFinding::Redundant { file: entry_rel });
            }
            members.push(stem.to_string());
        }

        let mut by_token: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for member in &members {
            if let Some((token, _)) = member.split_once('_') {
                by_token.entry(token).or_default().push(member.clone());
            }
        }
        for (token, mut group) in by_token {
            if group.len() >= 2 {
                group.sort();
                findings.push(ModulePrefixFinding::Group {
                    dir: rel.to_path_buf(),
                    token: token.to_string(),
                    members: group,
                });
            }
        }

        for child in children {
            self.scan_dir(&child, findings)?;
        }
        Ok(())
    }
}
