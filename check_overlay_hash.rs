//! ```cargo
//! [dependencies]
//! toml_edit = "0.25.22"
//! ```
extern crate toml_edit;
use std::fs::{self, File};
use std::io::Write;
use std::process::Command;
use toml_edit::{table, value, DocumentMut, Entry, Formatted, Item, Value};
const EMPTY_HASH: &'static str = "0";
const MANIFEST_PATH: &'static str = "./overlay/hash-record.toml";

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mark = match args.as_slice() {
        [] => None,
        [flag, mod_name] if flag == "--mark" => Some(mod_name.as_str()),
        _ => panic!("Usage: check_overlay_hash [--mark <modname>]"),
    };

    let hash_record = fs::read_to_string(MANIFEST_PATH).expect("Failed to read hash-record.toml");
    let mut document = hash_record
        .parse::<DocumentMut>()
        .expect("hash-record.toml has invalid contents!");

    let mod_names = if let Some(mod_name) = mark {
        let names = get_mod_names();
        assert!(
            names.iter().any(|name| name == mod_name),
            "Mod {mod_name} is not listed in upstreams"
        );
        vec![mod_name.to_owned()]
    } else {
        get_mod_names()
    };

    let mut to_check = vec![];
    for name in mod_names {
        let mod_entry = document.entry(&name);
        let table = match mod_entry {
            Entry::Occupied(e) => match e.into_mut() {
                Item::Table(table) => table,
                other => {
                    *other = table();
                    let Item::Table(v) = other else {
                        unreachable!()
                    };
                    v
                }
            },
            Entry::Vacant(e) => {
                let Item::Table(v) = e.insert(table()) else {
                    unreachable!()
                };
                v
            }
        };
        let original_hash = get_original_hash(&name);
        table["original-buildscripts-hash"] = value(&original_hash);
        if mark.is_some() {
            table["last-checked-hash"] = value(&original_hash);
            println!("Marked {name} as checked at {original_hash}");
            continue;
        }

        let last_checked = match table.entry("last-checked-hash") {
            Entry::Occupied(e) => match e.into_mut() {
                Item::Value(v) => match v {
                    Value::String(s) => s.value().as_str(),
                    other => {
                        *other = Value::String(Formatted::new(EMPTY_HASH.to_string()));
                        EMPTY_HASH
                    }
                },
                other => {
                    *other = value(EMPTY_HASH);
                    EMPTY_HASH
                }
            },
            Entry::Vacant(e) => {
                e.insert(value(EMPTY_HASH));
                EMPTY_HASH
            }
        };

        if last_checked != &original_hash {
            to_check.push(name);
        }
    }

    for outdated in to_check {
        println!("Mod {outdated} should be checkd");
    }
    save(document.to_string());
}

fn get_mod_names() -> Vec<String> {
    let output = Command::new("git")
        .args([
            "config",
            "--file",
            "upstreams",
            "--null",
            "--name-only",
            "--get-regexp",
            r"^mod\..+\.url$",
        ])
        .output()
        .expect("Failed to run git config");
    assert!(
        output.status.success(),
        "Failed to read mod URLs from upstreams: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8(output.stdout)
        .expect("Mod names must be UTF-8")
        .split_terminator('\0')
        .map(|key| {
            key.strip_prefix("mod.")
                .unwrap()
                .strip_suffix(".url")
                .unwrap()
                .to_owned()
        })
        .collect()
}

// todo: use stored filter instead of writing out filter here
fn get_original_hash(mod_name: &str) -> String {
    run_command("josh-filter", &[&format!(":/mods/{mod_name}:[::**/build.gradle,::**/settings.gradle,::**/build.gradle.kts,::**/settings.gradle.kts]"), "nofilter"])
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

fn save(contents: String) {
    let mut file = File::create(MANIFEST_PATH).expect("Failed to read hash-record.toml");
    file.write_all(contents.as_bytes());
    file.flush().unwrap();
}
