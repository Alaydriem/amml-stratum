use std::path::{Path, PathBuf};

use stratum_tools::ModulePrefixScanner;

#[test]
fn no_crate_has_flat_prefixed_modules() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let skip = ["core/benches", "ui/tests/rules", "target"].iter().map(PathBuf::from).collect();

    let findings = ModulePrefixScanner::new(root, skip).scan().unwrap();

    assert!(findings.is_empty(), "flat prefixed modules found:\n{findings:#?}");
}
