//! Gate (shrink-only): which files name a `Key::<variant>` outside the adapter (cut E2, move 1).
//!
//! The ONE place that knows the keys is the adapter: `fs-components-form` `key.rs` (the neutral names and the key names of the data) and
//! `fs-components-core` `keys.rs` (`bind_keys`, `bind_words`). Every other file reacts to ACTION WORDS (`data/key-actions.toml`). The files
//! that still name a key are listed in `key_arms_old_stock.txt` (one path below `crates/` per line); the list may only get shorter:
//! - a file that is not listed and names a key is RED (a new break);
//! - a listed file that no longer names a key is RED until it leaves the list;
//! - a listed path that does not exist is RED.
//!
//! Mutants (proven 23.12. by a temporary edit, then reverted): a new `Key::Up` in an unlisted file -> `a_new_file_naming_a_key_is_red`;
//! a listed file cleaned and left in the list -> `a_listed_file_that_is_clean_must_leave_the_list`.
//!
//! Pattern: Specification with an old-stock list (CLAUDE.md 7a.14).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The adapter and the data parse: allowed to name a key.
const ADAPTER: [&str; 2] = [
    "fs-components-form/src/key.rs",
    "fs-components-core/src/keys.rs",
];

fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .to_path_buf()
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Does `text` name `Key::<Variant>` in code (a comment, whole line or at the end of a line, does not count; `KeyEvent::`, `ColumnKey::` do not either)?
fn names_a_key(text: &str) -> bool {
    text.lines()
        .map(|line| line.split("//").next().unwrap_or(""))
        .any(|line| {
            line.match_indices("Key::").any(|(at, _)| {
                let before = line[..at].chars().next_back();
                let after = line[at + 5..].chars().next();
                !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
                    && after.is_some_and(|c| c.is_ascii_uppercase())
            })
        })
}

fn naming_files() -> BTreeSet<String> {
    let root = crates_dir();
    let mut found = BTreeSet::new();
    for krate in fs::read_dir(&root).expect("crates").flatten() {
        let mut files = Vec::new();
        rust_files(&krate.path().join("src"), &mut files);
        for file in files {
            let rel = file
                .strip_prefix(&root)
                .expect("below crates")
                .to_string_lossy()
                .replace('\\', "/");
            if !ADAPTER.contains(&rel.as_str())
                && fs::read_to_string(&file).is_ok_and(|t| names_a_key(&t))
            {
                found.insert(rel);
            }
        }
    }
    found
}

fn old_stock() -> BTreeSet<String> {
    include_str!("key_arms_old_stock.txt")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_new_file_naming_a_key_is_red() {
    let new: Vec<_> = naming_files().difference(&old_stock()).cloned().collect();
    assert!(
        new.is_empty(),
        "these files name a `Key::` variant outside the adapter; react to action words instead (data/key-actions.toml): {new:?}"
    );
}

#[test]
fn a_listed_file_that_is_clean_must_leave_the_list() {
    let clean: Vec<_> = old_stock().difference(&naming_files()).cloned().collect();
    assert!(
        clean.is_empty(),
        "these files no longer name a `Key::` variant: remove them from key_arms_old_stock.txt (the list only shrinks): {clean:?}"
    );
}

#[test]
fn a_listed_path_must_exist() {
    let root = crates_dir();
    let gone: Vec<_> = old_stock()
        .into_iter()
        .filter(|p| !root.join(p).is_file())
        .collect();
    assert!(gone.is_empty(), "listed but missing: {gone:?}");
}

#[test]
fn the_detector_sees_keys_and_not_look_alikes() {
    assert!(names_a_key("match k { Key::Up => 1, _ => 0 }"));
    assert!(names_a_key("x == Key::Other(93)"));
    assert!(!names_a_key(
        "let e = KeyEvent::new(a); ColumnKey::parse(b); // Key::Up"
    ));
    assert!(!names_a_key("Key::from_name(n)"));
}
