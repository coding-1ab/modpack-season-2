use std::env;
use std::fs;
use std::path::Path;
use std::process::{self, Command};

fn main() {
    let mut is_local = false;
    let mut path = None;
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--local" if !is_local => is_local = true,
            _ if !arg.starts_with('-') && path.is_none() => path = Some(arg),
            _ => {
                eprintln!("Usage: generate_diffs.rs [--local] [path]");
                process::exit(2);
            }
        }
    }

    let target = path.as_deref().unwrap_or("mods");
    let overlays = run_git(&[
        "ls-tree",
        "--name-only",
        "-rz",
        "nofilter:overlay",
        "--",
        target,
    ]);
    let mut matched = false;
    for file in overlays
        .split_terminator('\0')
        .filter(|p| p.starts_with("mods/"))
    {
        generate_diff(file, is_local);
        matched = true;
    }
    if !matched {
        eprintln!("No mod overlays found for {target}");
        process::exit(1);
    }
}

fn generate_diff(path: &str, is_local: bool) {
    let output = format!("diffs/{path}.diff");
    fs::create_dir_all(Path::new(&output).parent().unwrap()).unwrap();
    // Some build scripts are introduced by the overlay.
    let original = if run_git(&["ls-tree", "nofilter", "--", path]).is_empty() {
        run_git(&["hash-object", "-w", "--stdin"]).trim().to_owned()
    } else {
        format!("nofilter:{path}")
    };
    let new = if is_local {
        format!("{path}")
    } else {
        format!("nofilter:overlay/{path}")
    };

    let args: &[&str] = if is_local {
        &[
            "diff",
            "--minimal",
            "--output",
            &output,
            &original,
            "--",
            &new,
        ]
    } else {
        &["diff", "--minimal", "--output", &output, &original, &new]
    };
    run_git(args);
}

fn run_git(args: &[&str]) -> String {
    println!("+git {}", args.join(" "));
    let output = Command::new("git")
        .args(args)
        .output()
        .expect("failed to run git");
    if !output.status.success() {
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
        process::exit(1);
    }
    String::from_utf8(output.stdout).unwrap()
}
