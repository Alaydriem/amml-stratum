use std::path::PathBuf;

use stratum_tools::{ModulePrefixFinding, ModulePrefixScanner};
use tempfile::TempDir;

struct TreeFixture {
    dir: TempDir,
}

impl TreeFixture {
    fn new(files: &[&str]) -> Self {
        let dir = TempDir::new().unwrap();
        for file in files {
            let path = dir.path().join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "").unwrap();
        }
        Self { dir }
    }

    fn scan(&self, skip: &[&str]) -> Vec<ModulePrefixFinding> {
        let skip = skip.iter().map(PathBuf::from).collect();
        ModulePrefixScanner::new(self.dir.path().to_path_buf(), skip).scan().unwrap()
    }
}

#[test]
fn two_files_with_one_token_are_a_group() {
    let tree = TreeFixture::new(&["a/ghost_ray.rs", "a/ghost_service.rs", "a/palette.rs"]);
    assert_eq!(
        tree.scan(&[]),
        vec![ModulePrefixFinding::Group {
            dir: PathBuf::from("a"),
            token: "ghost".to_string(),
            members: vec!["ghost_ray".to_string(), "ghost_service".to_string()],
        }]
    );
}

#[test]
fn a_directory_counts_as_a_member() {
    let tree = TreeFixture::new(&["g/block_actor/cell.rs", "g/block_resolver.rs"]);
    assert_eq!(
        tree.scan(&[]),
        vec![ModulePrefixFinding::Group {
            dir: PathBuf::from("g"),
            token: "block".to_string(),
            members: vec!["block_actor".to_string(), "block_resolver".to_string()],
        }]
    );
}

#[test]
fn a_file_and_its_prefixed_sibling_are_not_a_group() {
    let tree = TreeFixture::new(&["g/job.rs", "g/job_mode.rs"]);
    assert!(tree.scan(&[]).is_empty());
}

#[test]
fn a_file_named_after_its_directory_is_redundant() {
    let tree = TreeFixture::new(&["marker/marker_id.rs", "marker/world_key.rs"]);
    assert_eq!(
        tree.scan(&[]),
        vec![ModulePrefixFinding::Redundant { file: PathBuf::from("marker").join("marker_id.rs") }]
    );
}

#[test]
fn a_skipped_path_gives_no_finding() {
    let tree = TreeFixture::new(&["benches/ghost_ray.rs", "benches/ghost_assembler.rs"]);
    assert!(tree.scan(&["benches"]).is_empty());
}

#[test]
fn mod_and_integration_files_are_not_members() {
    let tree = TreeFixture::new(&["t/mod.rs", "t/integration.rs", "t/main.rs"]);
    assert!(tree.scan(&[]).is_empty());
}
