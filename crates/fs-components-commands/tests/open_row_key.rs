//! The key of the gesture `open` (a double click's twin) in the shared shortcut set: Primary+Enter, colliding with nothing.
//!
//! Pattern: Registry tests (fixed id, fixed key).
//!
//! Mutant: the key is Alt+Enter (Properties in Windows Explorer and GNOME Files), or another standard command takes Primary+Enter.

use fs_components_commands::standard::OPEN_ROW;
use fs_components_commands::{Platform, Shortcut, conflicts, standard_commands};

#[test]
fn open_has_primary_enter_and_not_alt_enter() {
    let list = standard_commands();
    let open = list.get(&OPEN_ROW.into()).expect("the command is there");
    assert_eq!(open.shortcuts, [Shortcut::parse("Primary+Enter").unwrap()]);
    let alt = Shortcut::parse("Alt+Enter").unwrap();
    assert!(
        open.shortcuts
            .iter()
            .all(|s| !s.same_as(&alt, Platform::Linux))
    );
}

#[test]
fn the_shared_set_has_no_collision_on_any_platform() {
    for platform in [Platform::Linux, Platform::Windows, Platform::Mac] {
        assert_eq!(
            conflicts(&standard_commands(), platform),
            vec![],
            "{platform:?}"
        );
    }
}

#[test]
fn no_other_command_has_the_key_of_open() {
    let open = Shortcut::parse("Primary+Enter").unwrap();
    for command in standard_commands()
        .iter()
        .filter(|c| c.id.as_str() != OPEN_ROW)
    {
        for s in &command.shortcuts {
            assert!(!s.same_as(&open, Platform::Linux), "{:?}", command.id);
        }
    }
}
