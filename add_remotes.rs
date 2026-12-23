use std::{fs, process::Command};

struct Remote {
    name: String,
    url: String,
    local: String,
    branch: String,
}

fn github_path(url: &str) -> Option<&str> {
    url.strip_prefix("https://github.com/")
        .or_else(|| url.strip_prefix("http://github.com/"))
        .or_else(|| url.strip_prefix("git@github.com:"))
        .or_else(|| url.strip_prefix("ssh://git@github.com/"))
}

impl Remote {
    fn same_repository(&self, url: &str) -> bool {
        github_path(url).is_some_and(|path| Some(path) == github_path(&self.url))
    }

    fn ssh(&self) -> String {
        format!("git@github.com:{}", github_path(&self.url).unwrap())
    }
}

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

fn read_remotes() -> Vec<Remote> {
    let mut remotes = Vec::new();
    let contents = fs::read_to_string("upstreams").expect("Run from the modpack root");
    for (i, line) in contents.lines().enumerate() {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let [name, url, branch] = fields.as_slice() else {
            panic!("Invalid upstreams line {}", i + 1)
        };
        assert!(
            (url.starts_with("https://github.com/") || url.starts_with("http://github.com/"))
                && url.ends_with(".git"),
            "Invalid URL on line {}",
            i + 1
        );
        remotes.push(Remote {
            name: format!("mod-{}", name),
            url: url.to_string(),
            local: name.to_string(),
            branch: branch.to_string(),
        });
    }

    remotes
}

fn configure(remote: &Remote, ssh: bool) {
    let name = &remote.name;
    let target = if ssh {
        remote.ssh()
    } else {
        remote.url.clone()
    };
    if let Some(current) = config(&format!("remote.{name}.url")) {
        assert!(
            remote.same_repository(&current),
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
    let raw = Remote {
        name: "raw".into(),
        url: "https://github.com/coding-1ab/modpack-season-2.git".into(),
        local: "nofilter".into(),
        branch: "josh-test".into(),
    };
    configure(&raw, ssh);
    git(&["fetch", "--no-tags", "raw"]);
    if !has_ref("refs/heads/nofilter") {
        git(&["branch", "nofilter", "raw/josh-test"]);
    }
    track(&raw);
    git(&["config", "--local", "push.default", "upstream"]);
}

fn setup_mod(remote: &Remote, ssh: bool) {
    let name = &remote.name;
    let branch = &remote.branch;
    let local = &remote.local;
    configure(remote, ssh);
    git(&[
        "fetch",
        "--no-tags",
        name,
        &format!("+refs/heads/{branch}:refs/remotes/{name}/{branch}"),
    ]);

    if !has_ref(&format!("refs/heads/{local}")) {
        // Project the local snapshot without changing HEAD or FILTERED_HEAD.
        git(&["cat-file", "-e", &format!("nofilter:mods/{local}")]);
        let filter = format!(":/mods/{local}");
        let tmp = format!("refs/setup-mods/{}/{}", std::process::id(), local);
        println!("+ josh-filter {filter} nofilter");
        let status = Command::new("josh-filter")
            .args(["--update", &tmp, &filter, "nofilter"])
            .status()
            .unwrap();
        assert!(status.success(), "Failed to filter {}", local);
        git(&["branch", "--no-track", local, &tmp]);
        git(&["update-ref", "-d", &tmp]);
    }
    track(remote);
}

fn track(remote: &Remote) {
    let upstream = format!("{}/{}", remote.name, remote.branch);
    git(&["branch", "--set-upstream-to", &upstream, &remote.local]);
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let ssh = match args.as_slice() {
        [] => false,
        [flag] if flag == "--ssh" => true,
        _ => {
            eprintln!("Usage: add_remotes [--ssh]");
            std::process::exit(2);
        }
    };

    setup_nofilter(ssh);
    for remote in read_remotes() {
        setup_mod(&remote, ssh);
    }
}
