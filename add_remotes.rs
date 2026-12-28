pub mod upstreams;

use std::process::Command;
use upstreams::{remote_url, repository};

fn config(key: &str) -> Option<String> {
    let out = Command::new("git")
        .args(["config", "--get", key])
        .output()
        .unwrap();
    match out.status.code() {
        Some(0) => Some(String::from_utf8(out.stdout).unwrap().trim().to_owned()),
        Some(1) => None,
        _ => panic!("git config --get {} failed", key),
    }
}

fn git(args: &[&str]) {
    println!("+ git {}", args.join(" "));
    let status = Command::new("git").args(args).status().unwrap();
    assert!(
        status.success(),
        "git {} failed ({})",
        args.join(" "),
        status
    );
}

fn configure(name: &str, url: &str, ssh: bool) {
    let target = remote_url(url, ssh);
    if let Some(current) = config(&format!("remote.{name}.url")) {
        assert!(
            repository(&current) == repository(url),
            "Remote {} already points elsewhere. Check git remote -v",
            name
        );
        git(&["remote", "set-url", name, &target]);
    } else {
        git(&["remote", "add", name, &target]);
    }
}

fn has_ref(reference: &str) -> bool {
    Command::new("git")
        .args(["show-ref", "--verify", "--quiet", reference])
        .status()
        .unwrap()
        .success()
}

fn setup_nofilter(ssh: bool) {
    configure(
        "raw",
        "https://github.com/coding-1ab/modpack-season-2.git",
        ssh,
    );
    git(&["fetch", "--no-tags", "raw"]);
    if !has_ref("refs/heads/nofilter") {
        git(&["branch", "nofilter", "raw/josh-test"]);
    }
    track("nofilter", "raw", "josh-test");
    git(&["config", "--local", "push.default", "upstream"]);
}

fn setup_mod(entry: &upstreams::Mod, ssh: bool) {
    let name = entry.remote();
    let branch = &entry.branch;
    let local = &entry.name;
    configure(&name, &entry.url, ssh);
    configure(&entry.upstream_remote(), &entry.upstream, ssh);
    git(&[
        "fetch",
        "--no-tags",
        &name,
        &format!("+refs/heads/{branch}:refs/remotes/{name}/{branch}"),
    ]);

    if !has_ref(&format!("refs/heads/{local}")) {
        upstreams::with_mod_history(local, |reference| {
            upstreams::git(&["branch", "--no-track", local, reference]).map(|_| ())
        })
        .unwrap_or_else(|err| panic!("{}", err));
    }
    track(local, &name, branch);
}

fn track(local: &str, remote: &str, branch: &str) {
    git(&[
        "branch",
        "--set-upstream-to",
        &format!("{remote}/{branch}"),
        local,
    ]);
}

fn main() {
    let mut ssh = false;
    let mut selected_mod = None;
    for arg in std::env::args().skip(1) {
        if arg == "--help" || arg == "-h" {
            println!(
                "Usage: add_remotes [--ssh] [modname]\n\
                 \n\
                 Set up remotes and tracking branches for all mods, or only for modname.\n\
                 When modname is supplied, the shared nofilter branch setup is skipped.\n\
                 --ssh    Use SSH URLs for remotes (can appear before or after modname).\n\
                 -h, --help    Show this help."
            );
            return;
        } else if arg == "--ssh" {
            ssh = true;
        } else if arg.starts_with('-') || selected_mod.replace(arg).is_some() {
            eprintln!("Usage: add_remotes [--ssh] [modname]");
            std::process::exit(2);
        }
    }

    let remotes = upstreams::read();
    if let Some(name) = selected_mod {
        let Some(remote) = remotes.iter().find(|remote| remote.name == name) else {
            eprintln!("Unknown mod in upstreams: {name}");
            std::process::exit(2);
        };
        setup_mod(remote, ssh);
    } else {
        setup_nofilter(ssh);
        for remote in remotes {
            setup_mod(&remote, ssh);
        }
    }
}
