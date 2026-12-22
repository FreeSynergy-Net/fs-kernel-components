//! The reserved keys: the shipped default, the floor no data can lower, the platform spelling of `Primary`.
//!
//! Pattern: Test Kit. Mutants: drop a key of the floor from the data (`a_file_without_a_floor_key_is_refused`); let a
//! platform entry stand for all (`a_platform_entry_reserves_on_that_platform_only`); read `Primary` as Ctrl everywhere
//! (`primary_is_cmd_on_the_mac`); let `standard()` forget a floor key (`the_shipped_default_holds_the_whole_floor`).

use fs_components_commands::{Platform, RESERVED_FLOOR, ReservedKeys, ReservedKeysError, Shortcut};

const ALL: [Platform; 3] = [Platform::Linux, Platform::Windows, Platform::Mac];

fn key(text: &str) -> Shortcut {
    Shortcut::parse(text).unwrap()
}

/// The floor as a TOML file, one row per key, and `extra` rows after it.
fn file(extra: &str) -> String {
    rows(&RESERVED_FLOOR) + extra
}

/// One `[[reserved]]` row per key.
fn rows(keys: &[&str]) -> String {
    keys.iter()
        .flat_map(|k| ["[[reserved]]\nkey = \"", k, "\"\n"])
        .collect()
}

#[test]
fn the_shipped_default_holds_the_whole_floor() {
    let keys = ReservedKeys::standard();
    for p in ALL {
        for k in RESERVED_FLOOR {
            assert!(keys.reserved(&key(k), p), "{k} on {p:?}");
        }
    }
    assert_eq!(
        keys,
        ReservedKeys::from_toml(&file("")).unwrap(),
        "the file is the floor"
    );
}

#[test]
fn the_shipped_file_itself_is_read_not_the_fallback() {
    let shipped = include_str!("../data/reserved-keys.toml");
    assert_eq!(
        ReservedKeys::from_toml(shipped),
        Ok(ReservedKeys::standard())
    );
}

#[test]
fn free_keys_stay_free() {
    let keys = ReservedKeys::standard();
    for free in ["Shift+F1", "Control+F6", "Primary+S", "Delete", "F2"] {
        for p in ALL {
            assert!(!keys.reserved(&key(free), p), "{free} on {p:?}");
        }
    }
}

#[test]
fn primary_is_cmd_on_the_mac() {
    let keys = ReservedKeys::standard();
    assert!(keys.reserved(&key("Control+Q"), Platform::Linux));
    assert!(keys.reserved(&key("Control+Q"), Platform::Windows));
    assert!(!keys.reserved(&key("Control+Q"), Platform::Mac));
    assert!(keys.reserved(&key("Meta+Q"), Platform::Mac));
    assert!(!keys.reserved(&key("Meta+Q"), Platform::Linux));
}

#[test]
fn a_file_may_add_a_key() {
    let keys = ReservedKeys::from_toml(&file("[[reserved]]\nkey = \"F11\"\n")).unwrap();
    for p in ALL {
        assert!(keys.reserved(&key("F11"), p));
    }
    assert!(keys.texts().contains(&"F11".to_owned()));
}

#[test]
fn a_platform_entry_reserves_on_that_platform_only() {
    let keys = ReservedKeys::from_toml(&file("[[reserved]]\nkey = \"F11\"\nplatform = \"mac\"\n"))
        .unwrap();
    assert!(keys.reserved(&key("F11"), Platform::Mac));
    assert!(!keys.reserved(&key("F11"), Platform::Linux));
    assert!(!keys.reserved(&key("F11"), Platform::Windows));
}

#[test]
fn a_file_without_a_floor_key_is_refused() {
    for lost in RESERVED_FLOOR {
        let kept: Vec<&str> = RESERVED_FLOOR.into_iter().filter(|k| *k != lost).collect();
        let text = rows(&kept);
        assert_eq!(
            ReservedKeys::from_toml(&text),
            Err(ReservedKeysError::FloorLowered(lost.to_owned())),
            "{lost}"
        );
    }
}

#[test]
fn a_floor_key_for_one_platform_only_is_not_the_floor() {
    let text = file("").replace("key = \"F10\"\n", "key = \"F10\"\nplatform = \"linux\"\n");
    assert_eq!(
        ReservedKeys::from_toml(&text),
        Err(ReservedKeysError::FloorLowered("F10".to_owned()))
    );
}

#[test]
fn bad_files_are_refused_with_a_reason() {
    assert!(matches!(
        ReservedKeys::from_toml("= not toml"),
        Err(ReservedKeysError::Shape(_))
    ));
    assert!(matches!(
        ReservedKeys::from_toml(&file("[[reserved]]\nkey = \"Control+\"\n")),
        Err(ReservedKeysError::Key(..))
    ));
    assert!(matches!(
        ReservedKeys::from_toml(&file("[[reserved]]\nkey = \"F11\"\nplatform = \"amiga\"\n")),
        Err(ReservedKeysError::Platform(_))
    ));
    assert!(matches!(
        ReservedKeys::from_toml(&file("[[reserved]]\nplatform = \"mac\"\n")),
        Err(ReservedKeysError::Shape(_))
    ));
    assert_eq!(
        ReservedKeys::from_toml(""),
        Err(ReservedKeysError::FloorLowered(
            RESERVED_FLOOR[0].to_owned()
        )),
        "an empty file lowers the floor"
    );
}

#[test]
fn every_floor_entry_parses() {
    // `floor()` and the floor check skip a text that fails to parse: this row is what keeps the floor whole.
    assert_eq!(RESERVED_FLOOR.len(), 8);
    for k in RESERVED_FLOOR {
        assert!(Shortcut::parse(k).is_ok(), "{k} must parse");
    }
    let texts = ReservedKeys::floor().texts();
    assert_eq!(
        texts.len(),
        RESERVED_FLOOR.len(),
        "one reserved entry per floor key"
    );
}
