//! The key `role` of a block (contract 0.20): the host asks the catalog which blocks are frames, states and compositions.

use fs_components_catalog::{BLOCK_FILES, BlockCatalog, BlockRole, CONTRACT};

fn real() -> BlockCatalog {
    BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the contract reads")
}

fn role_of(name: &str) -> BlockRole {
    real().block(name).expect("a block of the contract").role()
}

#[test]
fn the_screens_of_the_shell_are_frames() {
    for name in ["app-window", "workbench", "detail-page"] {
        assert_eq!(role_of(name), BlockRole::Frame, "{name}");
    }
}

#[test]
fn the_blocks_the_window_draws_itself_are_states() {
    for name in ["empty-state", "partial-notice", "skeleton"] {
        assert_eq!(role_of(name), BlockRole::State, "{name}");
    }
}

#[test]
fn the_sidebar_is_a_composition_and_a_normal_block_is_an_element() {
    assert_eq!(role_of("sidebar"), BlockRole::Composition);
    assert_eq!(role_of("list"), BlockRole::Element);
}

#[test]
fn a_word_the_contract_does_not_know_is_refused() {
    let files = [(
        "x.toml",
        "[block.a]\naccepts = []\nrole = \"screen\"\n",
    )];
    let read = BlockCatalog::read(
        "[contract]\nversion = \"0.20.0\"\n[vocabulary]\nstates = [\"default\"]\n",
        &files,
    );
    assert!(read.is_err());
}
