//! The installed sound themes are listed and loaded by name through the theme registry.

use fs_components_sound::{Base, FolderSource, Origin};
use fs_components_styles::theme_registry::ThemeName;
use fs_components_styles::{ThemeKind, ThemeRegistry};

fn name(text: &str) -> ThemeName {
    ThemeName::parse(text).expect("a good name")
}

#[test]
fn a_folder_with_an_index_is_a_sound_set() {
    let dir = tempfile::tempdir().expect("dir");
    for (name, file) in [("soft", "index.theme"), ("half", "readme")] {
        std::fs::create_dir_all(dir.path().join(name)).expect("folder");
        std::fs::write(dir.path().join(name).join(file), "[Sound Theme]\n").expect("file");
    }
    let source = FolderSource::new(vec![Base {
        dir: dir.path().to_owned(),
        origin: Origin::User,
    }]);
    assert_eq!(source.names(ThemeKind::Sound), [name("soft")]);
    assert_eq!(source.names(ThemeKind::Style), Vec::<ThemeName>::new());
    assert!(source.load(ThemeKind::Sound, &name("soft")).is_ok());
    assert!(source.load(ThemeKind::Sound, &name("half")).is_err());
    // a path is no name: it never gets as far as the registry
    assert!(ThemeName::parse("../soft").is_err());
}
