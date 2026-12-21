//! The counter of the deprecated `contact_input` functions: uses may only go down (CLAUDE.md §7a.13); the baseline is today's count.
//! Pattern: none (a gate as a test; nearest: Ratchet) - reads the sources of every crate of the repo.

use std::path::Path;

/// Uses outside `contact_input` itself and the re-export, at the deprecating release 0.11.1: the people form switched to the kinds.
const BASELINE: usize = 0;
const NAMES: [&str; 5] = [
    "email_input",
    "phone_input",
    "email_problem",
    "phone_problem",
    "ContactOnChange",
];

fn count(dir: &Path, own: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            count(&path, own, found);
        } else if path.extension().is_some_and(|e| e == "rs") && path != own {
            let text = std::fs::read_to_string(&path).unwrap();
            for name in NAMES {
                if text.contains(name) {
                    found.push(format!("{}: {name}", path.display()));
                }
            }
        }
    }
}

#[test]
#[allow(clippy::absurd_extreme_comparisons)] // the baseline is a counter that may only go down; today it is 0
fn the_deprecated_contact_input_is_not_used_more_than_at_its_deprecation() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let own = Path::new(file!()).canonicalize().unwrap_or_default();
    let mut found = Vec::new();
    for krate in std::fs::read_dir(crates).unwrap() {
        let krate = krate.unwrap().path();
        for sub in ["src", "tests"] {
            let dir = krate.join(sub);
            if dir.is_dir() {
                count(&dir, &own, &mut found);
            }
        }
    }
    // the definition, its re-export and the kit table of the replacement name them; none else may
    found.retain(|f| {
        !f.contains("fs-components-primitives/src/contact_input")
            && !f.contains("fs-components-primitives/src/lib.rs")
            && !f.contains("contact_input_uses.rs")
            && !f.contains("contact_line.rs")
    });
    assert!(
        found.len() <= BASELINE,
        "new uses of deprecated contact_input: {found:?}"
    );
}
