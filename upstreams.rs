use std::{collections::BTreeMap, process::Command};

pub struct Mod {
    pub name: String,
    pub url: String,
    pub branch: String,
    pub upstream: String,
    pub upstream_branch: String,
    pub ignore_upstream: bool,
}

impl Mod {
    pub fn remote(&self) -> String {
        format!("mod-{}", self.name)
    }

    pub fn upstream_remote(&self) -> String {
        format!("upstream-{}", self.name)
    }
}

pub fn git(args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .output()
        .map_err(|err| format!("Failed to run git: {err}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_owned())
}

// Keep the projected history reachable without changing HEAD or FILTERED_HEAD.
pub fn with_mod_history(
    name: &str,
    action: impl FnOnce(&str) -> Result<(), String>,
) -> Result<(), String> {
    git(&["cat-file", "-e", &format!("nofilter:mods/{name}")])?;
    let filter = format!(":/mods/{name}");
    let tmp = format!("refs/setup-mods/{}/{name}", std::process::id());
    println!("+ josh-filter {filter} nofilter");
    let status = Command::new("josh-filter")
        .args(["--update", &tmp, &filter, "nofilter"])
        .status()
        .map_err(|err| format!("Failed to run josh-filter: {err}"))?;
    if !status.success() {
        return Err(format!("Failed to filter {name} ({status})"));
    }
    let result = action(&tmp);
    git(&["update-ref", "-d", &tmp])?;
    result
}

pub fn repository(url: &str) -> Option<(&str, &str)> {
    let (host, path) = if let Some(ssh) = url.strip_prefix("git@") {
        ssh.split_once(':')?
    } else {
        url.strip_prefix("https://")
            .or_else(|| url.strip_prefix("http://"))
            .or_else(|| url.strip_prefix("ssh://git@"))?
            .split_once('/')?
    };
    if !matches!(host, "github.com" | "gitlab.com") || !path.contains('/') {
        return None;
    }
    Some((host, path.strip_suffix(".git").unwrap_or(path)))
}

pub fn remote_url(url: &str, ssh: bool) -> String {
    let (host, path) = repository(url).expect("Invalid repository URL");
    if ssh {
        format!("git@{host}:{path}.git")
    } else {
        format!("https://{host}/{path}.git")
    }
}

pub fn read() -> Vec<Mod> {
    let contents = git(&[
        "config",
        "--file",
        "upstreams",
        "--null",
        "--get-regexp",
        r"^mod\..+\.(url|branch|upstream|upstream-branch|ignore-upstream)$",
    ])
    .unwrap_or_else(|err| panic!("Failed to read upstreams: {}", err));
    let mut mods = BTreeMap::new();
    for entry in contents.split_terminator('\0') {
        // Git emits a bare boolean key without a newline or value.
        let (key, value) = entry.split_once('\n').unwrap_or((entry, "true"));
        let (name, field) = key
            .strip_prefix("mod.")
            .and_then(|k| k.rsplit_once('.'))
            .expect("Expected [mod \"name\"] in upstreams");
        let fields = mods.entry(name).or_insert_with(BTreeMap::new);
        assert!(fields.insert(field, value).is_none(), "Duplicate {}", key);
    }
    assert!(!mods.is_empty(), "No mods in upstreams");

    let mut remotes = Vec::new();
    for (name, fields) in mods {
        let required = |key: &str| {
            fields
                .get(key)
                .copied()
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| panic!("Missing {} for mod {}", key, name))
        };
        let url = required("url");
        let branch = required("branch");
        let upstream = fields.get("upstream").copied().unwrap_or(url);
        let upstream_branch = fields.get("upstream-branch").copied().unwrap_or(branch);
        let ignore_upstream = match fields
            .get("ignore-upstream")
            .copied()
            .unwrap_or("false")
            .to_ascii_lowercase()
            .as_str()
        {
            "true" | "yes" | "on" | "1" => true,
            "false" | "no" | "off" | "0" | "" => false,
            _ => panic!("Invalid ignore-upstream for {}", name),
        };
        for address in [url, upstream] {
            assert!(
                repository(address).is_some(),
                "Invalid URL for {}: {}",
                name,
                address
            );
        }
        remotes.push(Mod {
            name: name.to_owned(),
            url: url.to_owned(),
            branch: branch.to_owned(),
            upstream: upstream.to_owned(),
            upstream_branch: upstream_branch.to_owned(),
            ignore_upstream,
        });
    }
    remotes
}
