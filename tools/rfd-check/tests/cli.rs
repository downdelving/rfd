//! Runs the built `rfd-check` binary against temporary trees.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A unique scratch directory that is removed on drop (even if a test fails).
struct Tmp(PathBuf);

impl Tmp {
    fn new(name: &str) -> Tmp {
        let dir = std::env::temp_dir().join(format!("rfd-check-cli-{}-{name}", std::process::id()));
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

const RULES: &str = "[roles.reader]\ndescription = \"Reads.\"\n\n\
    [kinds.process]\nreviewer_roles = [\"reader\"]\nmin_reviewers = 1\nhuman_approval = false\n";

const DOOR: &str = "[[door]]\nid = \"d\"\nkind = \"process\"\nwhat = \"w\"\nwhy = \"y\"\n\
    added_by = \"a\"\nadded = \"2020-01-01\"\nreview_by = \"2026-11-20\"\n\
    removal = { type = \"manual\", done = false }\n";

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A tree with valid registries and no RFDs.
fn tree(name: &str, doors: &str) -> Tmp {
    let tmp = Tmp::new(name);
    write(tmp.path(), "registry/ratification.toml", RULES);
    write(tmp.path(), "registry/back-doors.toml", doors);
    tmp
}

fn readme(state: &str) -> String {
    format!(
        "+++\nnumber = 1\ntitle = \"T\"\nstate = \"{state}\"\nkind = \"process\"\n\n\
         [[authors]]\nharness = \"h\"\nmodel = \"m\"\nsession = \"s\"\n+++\nBody\n"
    )
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rfd-check"))
        .args(args)
        .output()
        .unwrap()
}

fn run_in(root: &Path, extra: &[&str]) -> Output {
    let mut args = vec!["--root", root.to_str().unwrap()];
    args.extend_from_slice(extra);
    run(&args)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn git(root: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", text(&out.stderr));
}

fn git_repo(tmp: &Tmp) {
    git(tmp.path(), &["init", "--quiet"]);
    git(tmp.path(), &["config", "user.name", "test"]);
    git(
        tmp.path(),
        &["config", "user.email", "test@example.invalid"],
    );
    git(tmp.path(), &["config", "commit.gpgsign", "false"]);
}

#[test]
fn clean_tree_exits_zero_and_prints_nothing() {
    let tmp = tree("clean", "");
    let out = run_in(tmp.path(), &["--today", "2026-12-04"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(text(&out.stdout), "");
    assert_eq!(text(&out.stderr), "");
}

#[test]
fn problems_exit_one_and_are_printed_as_path_colon_message() {
    let tmp = tree("problems", "");
    write(tmp.path(), "rfd/0001-x/README.md", "no front matter\n");
    let out = run_in(tmp.path(), &["--today", "2026-12-04"]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = text(&out.stdout);
    assert!(
        stdout.starts_with("rfd/0001-x/README.md: "),
        "stdout was {stdout:?}"
    );
    assert_eq!(stdout.lines().count(), 1);
}

#[test]
fn warnings_do_not_change_the_exit_code() {
    let tmp = tree("warnings", DOOR);
    let out = run_in(tmp.path(), &["--today", "2026-12-04"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(text(&out.stdout), "");
    assert!(
        text(&out.stderr).starts_with("warning: registry/back-doors.toml: "),
        "stderr was {:?}",
        text(&out.stderr)
    );
}

#[test]
fn missing_today_exits_two() {
    let tmp = tree("no-today", "");
    let out = run_in(tmp.path(), &[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("usage"));
}

#[test]
fn malformed_today_and_bad_flags_exit_two() {
    let tmp = tree("bad-args", "");
    for extra in [
        vec!["--today", "tomorrow"],
        vec!["--today", "2026-12-04", "--bogus"],
        vec!["--today"],
        vec!["--today", "2026-12-04", "--base"],
    ] {
        let out = run_in(tmp.path(), &extra);
        assert_eq!(out.status.code(), Some(2), "args {extra:?}");
    }
}

#[test]
fn base_ref_catches_a_reverted_committed_rfd() {
    let tmp = tree("reverted", "");
    git_repo(&tmp);
    write(tmp.path(), "rfd/0001-x/README.md", &readme("committed"));
    git(tmp.path(), &["add", "."]);
    git(tmp.path(), &["commit", "--quiet", "-m", "base"]);

    write(tmp.path(), "rfd/0001-x/README.md", &readme("discussion"));
    let today = ["--today", "2026-12-04"];

    // Without a base there is nothing to compare against.
    let out = run_in(tmp.path(), &today);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stdout));

    let out = run_in(tmp.path(), &["--base", "HEAD", "--today", "2026-12-04"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stdout).starts_with("rfd/0001-x/README.md: "),
        "stdout was {:?}",
        text(&out.stdout)
    );
}

#[test]
fn unresolvable_base_exits_two() {
    let tmp = tree("bad-base", "");
    git_repo(&tmp);
    git(tmp.path(), &["add", "."]);
    git(tmp.path(), &["commit", "--quiet", "-m", "base"]);
    let out = run_in(
        tmp.path(),
        &["--base", "no-such-ref", "--today", "2026-12-04"],
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("no-such-ref"));
}

#[test]
fn the_real_repository_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = run_in(&root, &["--today", "2026-12-04"]);
    assert_eq!(out.status.code(), Some(0), "stdout: {}", text(&out.stdout));
}

fn commit_all(tmp: &Tmp) {
    git(tmp.path(), &["add", "."]);
    git(tmp.path(), &["commit", "--quiet", "-m", "base"]);
}

#[test]
fn base_works_when_root_is_a_subdirectory() {
    let tmp = Tmp::new("subdir");
    git_repo(&tmp);
    write(tmp.path(), "sub/registry/ratification.toml", RULES);
    write(tmp.path(), "sub/registry/back-doors.toml", "");
    write(tmp.path(), "sub/rfd/0001-x/README.md", &readme("committed"));
    commit_all(&tmp);
    write(
        tmp.path(),
        "sub/rfd/0001-x/README.md",
        &readme("discussion"),
    );

    let root = tmp.path().join("sub");
    let out = run_in(&root, &["--base", "HEAD", "--today", "2026-12-04"]);
    assert_eq!(out.status.code(), Some(1), "stderr: {}", text(&out.stderr));
    let stdout = text(&out.stdout);
    assert!(
        stdout.starts_with("rfd/0001-x/README.md: "),
        "stdout was {stdout:?}"
    );
}

#[test]
fn unparseable_base_rfd_is_a_warning() {
    let tmp = tree("broken-base", "");
    git_repo(&tmp);
    write(tmp.path(), "rfd/0001-x/README.md", "broken\n");
    commit_all(&tmp);
    write(tmp.path(), "rfd/0001-x/README.md", &readme("idea"));

    let out = run_in(tmp.path(), &["--base", "HEAD", "--today", "2026-12-04"]);
    assert_eq!(out.status.code(), Some(0), "stdout: {}", text(&out.stdout));
    let stderr = text(&out.stderr);
    assert!(
        stderr.starts_with("warning: rfd/0001-x/README.md: cannot read this RFD's state at HEAD: "),
        "stderr was {stderr:?}"
    );
}

#[test]
fn base_without_rfd_directory_is_fine() {
    let tmp = tree("no-rfd-base", "");
    git_repo(&tmp);
    commit_all(&tmp);
    write(tmp.path(), "rfd/0001-x/README.md", &readme("idea"));

    let out = run_in(tmp.path(), &["--base", "HEAD", "--today", "2026-12-04"]);
    assert_eq!(out.status.code(), Some(0), "stdout: {}", text(&out.stdout));
    assert_eq!(text(&out.stderr), "");
}

#[test]
fn missing_registry_file_is_a_problem() {
    let tmp = tree("no-registry", "");
    fs::remove_file(tmp.path().join("registry/ratification.toml")).unwrap();
    let out = run_in(tmp.path(), &["--today", "2026-12-04"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stdout).starts_with("registry/ratification.toml: "),
        "stdout was {:?}",
        text(&out.stdout)
    );
}
