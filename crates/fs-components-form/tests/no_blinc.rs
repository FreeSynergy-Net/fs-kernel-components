//! The neutral form contract carries no Blinc: nothing of the normal dependency tree of this crate is a `blinc_*` crate.
//!
//! Pattern: none (a gate test). Reading a style from a CSS file needs Blinc's parser, so that lives in `fs-components-themes`; the
//! host passes the `&'static Style` to `DrawCtx::new`. This test fails the day a Blinc crate comes back into the tree.

use std::process::Command;

#[test]
fn the_normal_tree_of_the_form_contract_has_no_blinc() {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .args([
            "tree",
            "-p",
            "fs-components-form",
            "-e",
            "normal",
            "--prefix",
            "none",
            "--offline",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo tree runs");
    assert!(
        out.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let tree = String::from_utf8_lossy(&out.stdout);
    assert!(
        tree.contains("fs-components-form"),
        "the tree is of this crate: {tree}"
    );
    let blinc: Vec<&str> = tree
        .lines()
        .filter(|l| l.to_lowercase().contains("blinc"))
        .collect();
    assert!(
        blinc.is_empty(),
        "Blinc is back in the tree of fs-components-form: {blinc:?}"
    );
}
