//! The RFD template must stay valid front matter and must not count as an RFD.

use rfd_check::*;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf()
}

#[test]
fn template_parses_as_an_idea() {
    let t = std::fs::read_to_string(workspace_root().join("template/README.md")).unwrap();
    let (m, body) = parse_rfd(Path::new("template/README.md"), &t).unwrap();
    assert_eq!(m.state, State::Idea);
    assert_eq!(m.number, 9999);
    for h in [
        "## Why",
        "## Proposal",
        "## What this leaves open",
        "## Alternatives",
        "## Open questions",
    ] {
        assert!(body.contains(h), "missing {h}");
    }
}

#[test]
fn template_is_not_treated_as_an_rfd() {
    let (rfds, _) = load_all(&workspace_root());
    assert!(rfds.iter().all(|r| r.meta.number != 9999));
}
