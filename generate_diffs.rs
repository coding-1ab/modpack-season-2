use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    list_overlays().lines().for_each(|path| {
        generate_diff(path);
    });
}

fn generate_diff(path: impl AsRef<Path> + Display) {
    let as_path = path.as_ref();
    let mut diff_path = PathBuf::from("./diffs");
    diff_path.push(as_path.parent().unwrap());
    fs::create_dir_all(diff_path).unwrap();
    run_command(
        "git",
        &[
            "--no-pager",
            "diff",
            &format!("nofilter:{path}"),
            &format!("nofilter:overlay/{path}"),
            "--output",
            &format!("diffs/{path}.diff"),
            "--minimal",
        ],
    );
}

fn run_command(base: &str, args: &[&str]) -> String {
    let mut command = Command::new(base);
    command.args(args);
    let joined = {
        let mut joined = String::new();
        for arg in args {
            joined.push_str(arg);
            joined.push_str(" ");
        }
        joined
    };

    println!("+{base} {joined}");
    let output = command.output().expect("failed to execute process");
    let output = str::from_utf8(&output.stdout).unwrap().trim().to_string();
    output
}

fn list_overlays() -> String {
    run_command("josh-filter", &[":/overlay/mods:prefix=mods/", "nofilter"]);
    run_command("git", &["ls-tree", "--name-only", "-r", "FILTERED_HEAD"])
}
