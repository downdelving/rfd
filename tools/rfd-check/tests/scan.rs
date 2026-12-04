use rfd_check::{check_numbering, load_all, Problem};
use std::fs;
use std::path::{Path, PathBuf};

/// A unique scratch directory that is removed on drop (even if a test fails).
struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Tmp {
        let dir =
            std::env::temp_dir().join(format!("rfd-check-scan-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Tmp(dir)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn readme(number: u32) -> String {
    format!(
        "+++\nnumber = {number}\ntitle = \"T\"\nstate = \"idea\"\nkind = \"process\"\n\n\
         [[authors]]\nharness = \"h\"\nmodel = \"m\"\nsession = \"s\"\n+++\nBody\n"
    )
}

fn add_rfd(root: &Path, dir: &str, text: &str) {
    let d = root.join("rfd").join(dir);
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join("README.md"), text).unwrap();
}

fn load_numbering(root: &Path) -> Vec<Problem> {
    let (rfds, mut problems) = load_all(root);
    problems.extend(check_numbering(&rfds));
    problems
}

#[test]
fn loads_in_directory_order() {
    let t = Tmp::new("order");
    add_rfd(t.path(), "0002-b", &readme(2));
    add_rfd(t.path(), "0001-a", &readme(1));
    let (rfds, problems) = load_all(t.path());
    assert!(problems.is_empty(), "{problems:?}");
    let dirs: Vec<_> = rfds.iter().map(|r| r.dir.clone()).collect();
    assert_eq!(
        dirs,
        vec![PathBuf::from("rfd/0001-a"), PathBuf::from("rfd/0002-b")]
    );
    let numbers: Vec<_> = rfds.iter().map(|r| r.meta.number).collect();
    assert_eq!(numbers, vec![1, 2]);
    assert_eq!(rfds[0].body, "Body\n");
    assert!(check_numbering(&rfds).is_empty());
}

#[test]
fn missing_rfd_directory_is_valid() {
    let t = Tmp::new("empty");
    let (rfds, problems) = load_all(t.path());
    assert!(rfds.is_empty());
    assert!(problems.is_empty());
}

#[test]
fn hidden_files_are_ignored() {
    let t = Tmp::new("hidden");
    add_rfd(t.path(), "0001-a", &readme(1));
    fs::write(t.path().join("rfd/.DS_Store"), "x").unwrap();
    fs::write(t.path().join("rfd/.gitkeep"), "").unwrap();
    let (rfds, problems) = load_all(t.path());
    assert_eq!(rfds.len(), 1);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn duplicate_numbers_name_both_paths() {
    let t = Tmp::new("dup");
    add_rfd(t.path(), "0003-a", &readme(3));
    add_rfd(t.path(), "0003-b", &readme(3));
    let problems = load_numbering(t.path());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].message.contains("0003-a"),
        "{}",
        problems[0].message
    );
    assert!(
        problems[0].message.contains("0003-b"),
        "{}",
        problems[0].message
    );
    assert!(problems[0].path.starts_with("rfd"));
}

#[test]
fn directory_number_must_match_metadata() {
    let t = Tmp::new("mismatch");
    add_rfd(t.path(), "0004-x", &readme(5));
    let problems = load_numbering(t.path());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, PathBuf::from("rfd/0004-x/README.md"));
    assert!(problems[0].message.contains('4') && problems[0].message.contains('5'));
}

#[test]
fn number_zero_is_not_allowed() {
    let t = Tmp::new("zero");
    add_rfd(t.path(), "0000-x", &readme(0));
    let problems = load_numbering(t.path());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, PathBuf::from("rfd/0000-x/README.md"));
    assert!(
        problems[0].message.contains("0000"),
        "{}",
        problems[0].message
    );
}

#[test]
fn stray_file_under_rfd_is_a_problem() {
    let t = Tmp::new("stray");
    add_rfd(t.path(), "0001-a", &readme(1));
    fs::write(t.path().join("rfd/notes.md"), "hi").unwrap();
    let (rfds, problems) = load_all(t.path());
    assert_eq!(rfds.len(), 1);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, PathBuf::from("rfd/notes.md"));
    assert!(
        problems[0].message.contains("only directories"),
        "{}",
        problems[0].message
    );
}

#[test]
fn bad_slug_is_a_problem() {
    let t = Tmp::new("slug");
    add_rfd(t.path(), "0005-Über Plan", &readme(5));
    add_rfd(t.path(), "0001-a", &readme(1));
    let (rfds, problems) = load_all(t.path());
    assert_eq!(rfds.len(), 1, "bad directory must not be loaded");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, PathBuf::from("rfd/0005-Über Plan"));
    assert!(
        problems[0].message.contains("NNNN-slug"),
        "{}",
        problems[0].message
    );
}

#[test]
fn directory_without_readme_is_a_problem() {
    let t = Tmp::new("noreadme");
    fs::create_dir_all(t.path().join("rfd/0006-empty")).unwrap();
    let (rfds, problems) = load_all(t.path());
    assert!(rfds.is_empty());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, PathBuf::from("rfd/0006-empty"));
    assert!(
        problems[0].message.contains("README.md"),
        "{}",
        problems[0].message
    );
}

#[test]
fn unparseable_rfd_is_reported_and_others_still_load() {
    let t = Tmp::new("unparseable");
    add_rfd(t.path(), "0001-a", "no front matter here\n");
    add_rfd(t.path(), "0002-b", &readme(2));
    let (rfds, problems) = load_all(t.path());
    assert_eq!(rfds.len(), 1);
    assert_eq!(rfds[0].dir, PathBuf::from("rfd/0002-b"));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, PathBuf::from("rfd/0001-a/README.md"));
    assert!(
        problems[0].message.contains("+++"),
        "{}",
        problems[0].message
    );
}
