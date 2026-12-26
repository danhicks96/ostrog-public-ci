//! W128 Step 0 guard (W149 Q2): the count of `// scaffold:` comments in `crates/hf-sim/src`
//! equals the number of entries in `docs/scaffold-manifest.toml`. The manifest carries no line
//! numbers (they drift); the count is the cheap integrity check that a tag was not dropped or
//! added without its manifest row.

use std::fs;
use std::path::Path;

fn count_scaffold_comments(src: &Path) -> usize {
    let mut n = 0;
    for entry in fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            n += count_scaffold_comments(&path);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = fs::read_to_string(&path).unwrap();
            n += text.lines().filter(|l| l.contains("// scaffold:")).count();
        }
    }
    n
}

#[test]
fn scaffold_comment_count_equals_manifest_entries() {
    let root = env!("CARGO_MANIFEST_DIR");
    let tagged = count_scaffold_comments(Path::new(root).join("src").as_path());
    let manifest = fs::read_to_string(Path::new(root).join("../../docs/scaffold-manifest.toml"))
        .expect("docs/scaffold-manifest.toml exists at the workspace root");
    let entries = manifest.matches("[[site]]").count();
    assert_eq!(
        tagged, entries,
        "{tagged} `// scaffold:` comments in crates/hf-sim/src but {entries} manifest entries; \
         every tag needs a manifest row and every row a tag (W149 Q2)"
    );
}
