//! The installed sound themes behind the one theme registry.
//!
//! Pattern: Adapter – [`ThemeRegistry`] (kind `Sound`) over the base directories of the Sound Theme Specification that
//! [`FolderSource`] searches, so that a sound set is listed and chosen by name like a style or an icon set. The folder `sound/`
//! of our theme directories is not used: sound themes live where the freedesktop specification puts them.

use fs_components_styles::theme_registry::ThemeName;
use fs_components_styles::{ThemeError, ThemeFile, ThemeKind, ThemeRef, ThemeRegistry};

use crate::FolderSource;
use crate::port::Origin;

impl ThemeRegistry for FolderSource {
    fn names(&self, kind: ThemeKind) -> Vec<ThemeName> {
        if kind != ThemeKind::Sound {
            return Vec::new();
        }
        let mut names: Vec<ThemeName> = self
            .bases()
            .iter()
            .filter_map(|b| std::fs::read_dir(&b.dir).ok())
            .flatten()
            .filter_map(Result::ok)
            .filter(|e| e.path().join(kind.index_file()).is_file())
            // A folder whose name is not a good name (a hidden one, a blank) is no sound set.
            .filter_map(|e| ThemeName::parse(&e.file_name().into_string().ok()?).ok())
            .collect();
        names.sort();
        names.dedup();
        names
    }

    fn load(&self, kind: ThemeKind, name: &ThemeName) -> Result<ThemeFile, ThemeError> {
        // the list is the check: a path or a hidden name is no entry of a folder
        if !self.names(kind).iter().any(|n| n == name) {
            return Err(ThemeError::NotFound(ThemeRef::any(name.clone())));
        }
        for base in self.bases() {
            let path = base.dir.join(name.as_str()).join(kind.index_file());
            if path.is_file() {
                let text = std::fs::read_to_string(&path)
                    .map_err(|e| ThemeError::Unreadable(format!("{}: {e}", path.display())))?;
                let origin = match base.origin {
                    Origin::User => fs_components_styles::Origin::User,
                    Origin::System => fs_components_styles::Origin::System,
                };
                return Ok(ThemeFile {
                    name: name.clone(),
                    origin,
                    text,
                });
            }
        }
        Err(ThemeError::NotFound(ThemeRef::any(name.clone())))
    }
}
