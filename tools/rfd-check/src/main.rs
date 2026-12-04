use rfd_check::{read_base_states, run_checks};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: rfd-check [--root <dir>] [--base <git-ref>] --today <YYYY-MM-DD>";

struct Args {
    root: PathBuf,
    base: Option<String>,
    today: String,
}

/// True for the shape `YYYY-MM-DD` (digits and hyphens only).
fn date_shaped(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

fn parse_args() -> Result<Args, String> {
    let mut root = PathBuf::from(".");
    let mut base = None;
    let mut today = None;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--root" => root = PathBuf::from(value()?),
            "--base" => base = Some(value()?),
            "--today" => today = Some(value()?),
            _ => return Err(format!("unknown argument {flag:?}")),
        }
    }
    let today = today.ok_or("--today is required")?;
    if !date_shaped(&today) {
        return Err(format!("--today {today:?} is not shaped YYYY-MM-DD"));
    }
    Ok(Args { root, base, today })
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("rfd-check: {e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let mut warnings = Vec::new();
    let old = match &args.base {
        Some(base) => match read_base_states(&args.root, base) {
            Ok((states, base_warnings)) => {
                warnings = base_warnings;
                Some(states)
            }
            Err(e) => {
                eprintln!("rfd-check: {e}");
                return ExitCode::from(2);
            }
        },
        None => None,
    };
    let (problems, run_warnings) = run_checks(&args.root, old.as_ref(), &args.today);
    warnings.extend(run_warnings);
    for p in &warnings {
        eprintln!("warning: {}: {}", p.path.display(), p.message);
    }
    for p in &problems {
        println!("{}: {}", p.path.display(), p.message);
    }
    ExitCode::from(u8::from(!problems.is_empty()))
}
