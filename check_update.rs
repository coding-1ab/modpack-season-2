pub mod upstreams;

use upstreams::{git, Mod};

fn check_update(entry: &Mod) -> Result<(), String> {
    let remote = entry.upstream_remote();
    let branch = &entry.upstream_branch;
    let reference = format!("refs/remotes/{remote}/{branch}");
    println!("+ git fetch {remote} {branch}");
    git(&[
        "fetch",
        "--no-tags",
        "--no-auto-maintenance",
        &remote,
        &format!("+refs/heads/{branch}:{reference}"),
    ])?;

    upstreams::with_mod_history(&entry.name, |snapshot| {
        let changes = git(&[
            "log",
            "--oneline",
            &format!("{snapshot}..{reference}"),
            "--",
        ])?;
        if !changes.is_empty() {
            println!(
                "{}: 업스트림에서 받아와야 하는 새로운 커밋들 ({remote}/{branch}):",
                entry.name
            );
            println!("{changes}");
        }
        Ok(())
    })
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let selected = args.next();
    if args.next().is_some() {
        return Err("사용법: check_update [모드 이름]".to_owned());
    }

    git(&["rev-parse", "--verify", "refs/heads/nofilter^{commit}"]).map_err(|_| {
        "로컬 nofilter 브랜치가 필요합니다. add_remotes를 먼저 실행하세요.".to_owned()
    })?;
    let mods = upstreams::read();
    if let Some(name) = selected {
        let entry = mods
            .iter()
            .find(|entry| entry.name == name)
            .ok_or_else(|| format!("upstreams에 등록되지 않은 모드입니다: {name}"))?;
        return check_update(entry);
    }

    let mut failed = Vec::new();
    for entry in mods {
        if entry.ignore_upstream {
            continue;
        }
        if let Err(err) = check_update(&entry) {
            eprintln!("{}: {}", entry.name, err);
            failed.push(entry.name);
        }
    }
    if !failed.is_empty() {
        return Err(format!("업데이트 확인 실패: {}", failed.join(", ")));
    }
    Ok(())
}
