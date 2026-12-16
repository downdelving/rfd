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

/// A tree with valid registries and no RFDs. The front-door registry is
/// empty.
fn tree(name: &str, doors: &str) -> Tmp {
    let tmp = Tmp::new(name);
    write(tmp.path(), "registry/ratification.toml", RULES);
    write(tmp.path(), "registry/back-doors.toml", doors);
    write(tmp.path(), "registry/front-doors.toml", "");
    tmp
}

fn readme(state: &str) -> String {
    format!(
        "+++\nnumber = 1\ntitle = \"T\"\nstate = \"{state}\"\nkind = \"process\"\nreserve = false\n\n\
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
        vec!["--today", "2027-99-99"],
        vec!["--today", "2027-02-30"],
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
    write(tmp.path(), "sub/registry/front-doors.toml", "");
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
fn unparseable_base_rfd_is_a_warning_and_needs_a_line() {
    // The warning is kept; the change itself fails closed (RFD 0017 T2):
    // with no readable base copy, it needs a line to pass.
    let tmp = tree("broken-base", "");
    git_repo(&tmp);
    write(tmp.path(), "rfd/0001-x/README.md", "broken\n");
    commit_all(&tmp);
    write(tmp.path(), "rfd/0001-x/README.md", &readme("idea"));
    let args = ["--base", "HEAD", "--today", "2026-12-04"];

    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(1), "stdout: {}", text(&out.stdout));
    assert!(
        text(&out.stdout).contains("could not be read"),
        "stdout was {:?}",
        text(&out.stdout)
    );
    let stderr = text(&out.stderr);
    assert!(
        stderr.starts_with("warning: rfd/0001-x/README.md: cannot read this RFD's state at HEAD: "),
        "stderr was {stderr:?}"
    );

    let line = "[[approval]]\nrfd = 1\ncommit = \"0123abc\"\n";
    write(tmp.path(), "registry/approvals.toml", line);
    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(0), "stdout: {}", text(&out.stdout));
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

/// RFD 0011, Z6: `rfd-check doors --exposed <file> --today <date>`.
#[test]
fn doors_subcommand_passes_the_example_and_fails_a_mismatch() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/doors-format-1.toml");
    let (root, example) = (root.to_str().unwrap(), example.to_str().unwrap());
    let out = run(&[
        "doors",
        "--root",
        root,
        "--exposed",
        example,
        "--today",
        "2026-12-06",
    ]);
    assert_eq!(out.status.code(), Some(0), "stdout: {}", text(&out.stdout));
    assert_eq!(text(&out.stdout), "");

    let tmp = Tmp::new("doors-mismatch");
    let bad = fs::read_to_string(example)
        .unwrap()
        .replace("name = \"look\"", "name = \"fly\"");
    write(tmp.path(), "doors.toml", &bad);
    let bad = tmp.path().join("doors.toml");
    let out = run(&[
        "doors",
        "--root",
        root,
        "--exposed",
        bad.to_str().unwrap(),
        "--today",
        "2026-12-06",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stdout).contains("tool \"fly\" is not in the entry"),
        "{}",
        text(&out.stdout)
    );

    write(tmp.path(), "doors.toml", "[[door]]\nid = \"x\"\n");
    let out = run(&[
        "doors",
        "--root",
        root,
        "--exposed",
        bad.to_str().unwrap(),
        "--today",
        "2026-12-06",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stdout).contains("no format"),
        "{}",
        text(&out.stdout)
    );
}

#[test]
fn doors_subcommand_bad_arguments_exit_two() {
    let tmp = tree("doors-args", "");
    write(tmp.path(), "doors.toml", "format = 1\n");
    let file = tmp.path().join("doors.toml");
    let file = file.to_str().unwrap();
    let missing = tmp.path().join("absent.toml");
    let root = tmp.path().to_str().unwrap();
    for extra in [
        vec!["doors", "--today", "2026-12-06"],
        vec!["doors", "--exposed", file],
        vec!["doors", "--exposed", file, "--today", "soon"],
        vec!["doors", "--exposed", file, "--today", "2027-99-99"],
        vec!["doors", "--exposed", file, "--today", "2027-02-30"],
        vec![
            "doors",
            "--exposed",
            file,
            "--today",
            "2026-12-06",
            "--base",
            "HEAD",
        ],
        vec!["--exposed", file, "--today", "2026-12-06"],
        vec![
            "doors",
            "--exposed",
            missing.to_str().unwrap(),
            "--today",
            "2026-12-06",
        ],
    ] {
        // The subcommand comes first; --root follows it.
        let mut args = extra.clone();
        let at = usize::from(args.first() == Some(&"doors"));
        args.splice(at..at, ["--root", root]);
        let out = run(&args);
        assert_eq!(
            out.status.code(),
            Some(2),
            "args {args:?}: {}{}",
            text(&out.stdout),
            text(&out.stderr)
        );
        // Each is refused for its own reason, not for argument order.
        assert!(!text(&out.stderr).contains("unknown argument \"doors\""));
    }
    let out = run(&[
        "doors",
        "--root",
        root,
        "--exposed",
        file,
        "--today",
        "2026-12-06",
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stdout));
}

/// RFD 0022, S3: the front-door registry is checked on every run, as
/// `back-doors.toml` is: missing, malformed, or naming an RFD that is not a
/// gate, it fails.
#[test]
fn the_front_door_registry_is_checked_on_every_run() {
    let tmp = tree("front-missing", "");
    fs::remove_file(tmp.path().join("registry/front-doors.toml")).unwrap();
    let out = run_in(tmp.path(), &["--today", "2026-12-09"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stdout).starts_with("registry/front-doors.toml: cannot read front doors"),
        "{}",
        text(&out.stdout)
    );

    let entry = "[[door]]\nid = \"f\"\nwhat = \"w\"\ntransport = \"unix-socket\"\n\
                 authentication = \"pass\"\nsetting = \"s\"\nproject_accounts = \"p\"\n\
                 added = \"2026-12-09\"\nrfd = 1\n";
    for (text_of, needle) in [
        (format!("{entry}word = []\n"), "unknown field `word`"),
        (
            entry.replace("\"pass\"", "\"none\""),
            "front door \"f\": authentication must be \"pass\"",
        ),
        (
            entry.to_string(),
            "front door \"f\": rfd 1 is a process RFD, not a gate RFD",
        ),
    ] {
        let tmp = tree("front-bad", "");
        write(tmp.path(), "rfd/0001-x/README.md", &readme("discussion"));
        write(tmp.path(), "registry/front-doors.toml", &text_of);
        let out = run_in(tmp.path(), &["--today", "2026-12-09"]);
        assert_eq!(out.status.code(), Some(1), "{needle}");
        let stdout = text(&out.stdout);
        assert!(
            stdout.starts_with("registry/front-doors.toml: ") && stdout.contains(needle),
            "{needle}: {stdout}"
        );
    }
}

/// RFD 0022, S8.1: the `doors` job on the format-2 fixture against this
/// tree passes once RFD 22 is accepted, and until then fails on that alone.
#[test]
fn doors_subcommand_reads_format_2() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.join("../..");
    let fixture = manifest.join("tests/data/doors-format-2.toml");
    let out = run(&[
        "doors",
        "--root",
        root.to_str().unwrap(),
        "--exposed",
        fixture.to_str().unwrap(),
        "--today",
        "2026-12-09",
    ]);
    let stdout = text(&out.stdout);
    assert!(!stdout.contains("parse error"), "{stdout}");
    assert!(!stdout.contains("not format"), "{stdout}");
    match out.status.code() {
        Some(0) => assert_eq!(stdout, ""),
        Some(1) => {
            assert_eq!(stdout.lines().count(), 1, "{stdout}");
            assert!(
                stdout.contains("door \"mcp-front-door\": its entry's RFD 22 is "),
                "{stdout}"
            );
        }
        other => panic!("exit {other:?}: {stdout}"),
    }
}

#[test]
fn approvals_line_is_read_from_the_diff() {
    // RFD 0017 T2.3: unmarking needs a line added in the pull request's own
    // diff to registry/approvals.toml, absent on the base.
    let tmp = tree("approvals", "");
    git_repo(&tmp);
    let marked = readme("discussion").replace("reserve = false", "reserve = true");
    write(tmp.path(), "rfd/0001-x/README.md", &marked);
    commit_all(&tmp);
    write(tmp.path(), "rfd/0001-x/README.md", &readme("discussion"));
    let args = ["--base", "HEAD", "--today", "2026-12-04"];

    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(1), "stderr: {}", text(&out.stderr));
    assert!(
        text(&out.stdout).contains("registry/approvals.toml naming RFD 1 "),
        "stdout was {:?}",
        text(&out.stdout)
    );

    let line = "[[approval]]\nrfd = 1\ncommit = \"0123abc\"\n";
    write(tmp.path(), "registry/approvals.toml", line);
    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(0), "stdout: {}", text(&out.stdout));

    // A line already on the base is not one this change adds.
    commit_all(&tmp);
    write(tmp.path(), "rfd/0001-x/README.md", &marked);
    commit_all(&tmp);
    write(tmp.path(), "rfd/0001-x/README.md", &readme("discussion"));
    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(1), "stdout: {}", text(&out.stdout));
}

#[test]
fn malformed_head_approvals_file_fails_the_run() {
    let tmp = tree("bad-approvals", "");
    write(
        tmp.path(),
        "registry/approvals.toml",
        "[[approval]]\nrfd = 1\n",
    );
    let out = run_in(tmp.path(), &["--today", "2026-12-04"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        text(&out.stdout).starts_with("registry/approvals.toml: invalid approvals file"),
        "stdout was {:?}",
        text(&out.stdout)
    );
}

#[test]
fn the_base_registry_counts_too() {
    // RFD 0002 proposal 4: a pull request that drops `human_approval` for a
    // kind is judged under the base's registry, so editing an accepted RFD
    // of that kind in the same change still needs a line.
    let tmp = tree("base-registry", "");
    git_repo(&tmp);
    let strict = RULES.replace("human_approval = false", "human_approval = true");
    write(tmp.path(), "registry/ratification.toml", &strict);
    let accepted = readme("accepted").replace(
        "+++\nBody",
        "\n[[reviews]]\nrole = \"reader\"\nverdict = \"approve\"\ndate = \"2026-12-01\"\n\
         reviewer = { harness = \"h\", model = \"m\", session = \"r\" }\n\n\
         [human_approval]\nby = \"o\"\nwhere = \"w\"\ndate = \"2026-12-01\"\n+++\nBody",
    );
    write(tmp.path(), "rfd/0001-x/README.md", &accepted);
    commit_all(&tmp);
    let args = ["--base", "HEAD", "--today", "2026-12-04"];
    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(0), "stdout: {}", text(&out.stdout));

    write(tmp.path(), "registry/ratification.toml", RULES);
    write(
        tmp.path(),
        "rfd/0001-x/README.md",
        &accepted.replace("Body", "Changed"),
    );
    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(1), "stdout: {}", text(&out.stdout));
    assert!(
        text(&out.stdout).contains("changes the file"),
        "stdout was {:?}",
        text(&out.stdout)
    );
}

#[test]
fn an_unreadable_base_registry_fails_closed() {
    let tmp = tree("broken-base-registry", "");
    git_repo(&tmp);
    write(tmp.path(), "registry/ratification.toml", "not [toml");
    commit_all(&tmp);
    write(tmp.path(), "registry/ratification.toml", RULES);
    write(tmp.path(), "rfd/0001-x/README.md", &readme("idea"));
    let args = ["--base", "HEAD", "--today", "2026-12-04"];

    // An idea needs no line even so; the warning names the consequence.
    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(0), "stdout: {}", text(&out.stdout));
    let stderr = text(&out.stderr);
    assert!(
        stderr.contains("registry/ratification.toml: cannot read this file at HEAD, so every kind needs approval"),
        "stderr was {stderr:?}"
    );

    // Adding [human_approval] to it now does.
    let approved = readme("idea").replace(
        "+++\nBody",
        "\n[human_approval]\nby = \"o\"\nwhere = \"w\"\ndate = \"2026-12-01\"\n+++\nBody",
    );
    write(tmp.path(), "rfd/0001-x/README.md", &approved);
    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(1), "stdout: {}", text(&out.stdout));
    assert!(
        text(&out.stdout).contains("[human_approval] is added or changed"),
        "stdout was {:?}",
        text(&out.stdout)
    );
}

#[test]
fn a_delegated_acceptance_is_read_from_the_diff() {
    // RFD 0034 D6, end to end: the key on at base and head, a gate RFD
    // accepted by the controller with a line added to registry/delegated.toml.
    let tmp = tree("delegated", "");
    git_repo(&tmp);
    let rules = format!(
        "{RULES}[kinds.gate]\nreviewer_roles = [\"reader\"]\nmin_reviewers = 1\n\
         human_approval = true\ncontroller_may_accept = true\n"
    );
    write(tmp.path(), "registry/ratification.toml", &rules);
    let gate = |state: &str, record: &str| {
        readme(state)
            .replace("kind = \"process\"\nreserve = false", "kind = \"gate\"\nreserve = true")
            .replace(
                "+++\nBody",
                &format!(
                    "\n[[reviews]]\nrole = \"reader\"\nverdict = \"approve\"\ndate = \"2026-12-01\"\n\
                     reviewer = {{ harness = \"h\", model = \"m\", session = \"r\" }}\n{record}+++\nBody"
                ),
            )
    };
    write(tmp.path(), "rfd/0001-x/README.md", &gate("discussion", ""));
    commit_all(&tmp);
    let record = "\n[controller_acceptance]\nby = \"controller\"\nsession = \"c\"\n\
                  where = \"w, on the text as at commit 0123abc\"\ndate = \"2026-12-15\"\n";
    write(
        tmp.path(),
        "rfd/0001-x/README.md",
        &gate("accepted", record),
    );
    let args = ["--base", "HEAD", "--today", "2026-12-15"];

    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(1), "stderr: {}", text(&out.stderr));
    assert!(
        text(&out.stdout).contains("registry/delegated.toml naming RFD 1"),
        "stdout was {:?}",
        text(&out.stdout)
    );

    let line = "[[acceptance]]\nrfd = 1\ncommit = \"0123abc\"\nby = \"controller\"\n";
    write(tmp.path(), "registry/delegated.toml", line);
    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(0), "stdout: {}", text(&out.stdout));

    // D6's fourth case, a mode-only change included.
    let doors = tmp.path().join("registry/front-doors.toml");
    let mut perms = fs::metadata(&doors).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o755);
    fs::set_permissions(&doors, perms).unwrap();
    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(1), "stdout: {}", text(&out.stdout));
    assert!(
        text(&out.stdout).contains("but it changes registry/front-doors.toml (RFD 0034 D6)"),
        "stdout was {:?}",
        text(&out.stdout)
    );

    // Any other registry file changed, a new one included.
    write(tmp.path(), "registry/front-doors.toml", "# changed\n");
    write(tmp.path(), "registry/roles.toml", "");
    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(1), "stdout: {}", text(&out.stdout));
    for file in ["registry/front-doors.toml", "registry/roles.toml"] {
        assert!(
            text(&out.stdout).contains(&format!("but it changes {file} (RFD 0034 D6)")),
            "stdout was {:?}",
            text(&out.stdout)
        );
    }
}

/// Copies `from` into `to`, recursively.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap();
        }
    }
}

#[test]
fn a_delegated_rfd_cannot_supersede_rfd_0034_on_the_real_tree() {
    real_tree_probe(
        34,
        "rfd/0034-delegated-gates-companion/README.md",
        &[
            "it supersedes RFD 0034, which is his by number (RFD 0033 DG2 item 6)",
            "a line added for RFD 34 cannot stand",
            "registry/approvals.toml naming RFD 34 ",
        ],
    );
}

#[test]
fn a_delegated_rfd_cannot_supersede_rfd_0017_on_the_real_tree() {
    // The round-3 probe: RFD 0017 has [human_approval] and no approvals line.
    real_tree_probe(
        17,
        "rfd/0017-the-owners-reserve/README.md",
        &[
            "a line added for RFD 17 cannot stand",
            "it carries [human_approval], so he approved it",
            "registry/approvals.toml naming RFD 17 ",
        ],
    );
}

/// The reviewer's probe on a copy of this repository's rfd/ and registry/:
/// RFD p (gate, supersedes = [n], the controller's record), where p is one
/// past the largest number among the rfd/NNNN-* directories, so that it never
/// collides with a real RFD; RFD n set superseded by it touching no other
/// byte; and lines for p and n in registry/delegated.toml. It must fail with
/// each of `needles`.
fn real_tree_probe(n: u32, file: &str, needles: &[&str]) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tmp = Tmp::new(&format!("real-{n:04}"));
    for dir in ["rfd", "registry"] {
        copy_tree(&repo.join(dir), &tmp.path().join(dir));
    }
    git_repo(&tmp);
    commit_all(&tmp);
    let args = ["--base", "HEAD", "--today", "2026-12-15"];
    let out = run_in(tmp.path(), &args);
    assert_eq!(out.status.code(), Some(0), "stdout: {}", text(&out.stdout));

    let p = 1 + fs::read_dir(repo.join("rfd"))
        .unwrap()
        .filter_map(|e| {
            let name = e.unwrap().file_name().into_string().ok()?;
            let (num, _) = name.split_once('-')?;
            (num.len() == 4).then(|| num.parse::<u32>().ok())?
        })
        .max()
        .unwrap();
    let path = tmp.path().join(file);
    let old = fs::read_to_string(&path).unwrap();
    assert!(old.contains("\nstate = \"accepted\"\n"));
    let moved = old.replacen(
        "\nstate = \"accepted\"\n",
        &format!("\nstate = \"superseded\"\nsuperseded_by = {p}\n"),
        1,
    );
    fs::write(&path, moved).unwrap();
    let review = |role: &str, session: &str| {
        format!(
            "\n[[reviews]]\nrole = \"{role}\"\nverdict = \"approve\"\ndate = \"2026-12-15\"\n\
             reviewer = {{ harness = \"h\", model = \"m\", session = \"{session}\" }}\n"
        )
    };
    let probe = format!(
        "+++\nnumber = {p}\ntitle = \"Probe\"\nstate = \"accepted\"\nkind = \"gate\"\nreserve = true\n\
         supersedes = [{n}]\nauthors = [{{ harness = \"h\", model = \"m\", session = \"a\" }}]\n{}{}\n\
         [controller_acceptance]\nby = \"controller\"\nsession = \"c\"\n\
         where = \"w, on the text as at commit 0123abc\"\ndate = \"2026-12-15\"\n+++\nBody\n",
        review("generalist", "g"),
        review("dissenter", "d")
    );
    write(tmp.path(), &format!("rfd/{p:04}-probe/README.md"), &probe);
    let delegated = tmp.path().join("registry/delegated.toml");
    let mut lines = fs::read_to_string(&delegated).unwrap();
    for k in [p, n] {
        lines +=
            &format!("\n[[acceptance]]\nrfd = {k}\ncommit = \"0123abc\"\nby = \"controller\"\n");
    }
    fs::write(&delegated, lines).unwrap();

    let out = run_in(tmp.path(), &args);
    let stdout = text(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "stdout: {stdout}");
    for needle in needles {
        assert!(stdout.contains(needle), "no {needle:?} in {stdout:?}");
    }
}
