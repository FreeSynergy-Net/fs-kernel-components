//! The themes that come with the program, as the CSS files they are (no copy in Rust).
//!
//! Pattern: Adapter (`include_str!` text behind [`ThemeRegistry`], a [`MemoryRegistry`]). Why: a built-in theme is the same file a
//! package or the user would bring, so the reader has one path; the file is the one source of its values.

use fs_components_styles::style::StyleId;
use fs_components_styles::theme_registry::{MemoryRegistry, Origin, ThemeKind, ThemeName};

/// One theme added: its three texts under `<name>`, `<name>.light`, `<name>.dark`. A built-in name is always a good name; one
/// that is not (never, it is a constant of this crate) adds nothing.
fn add(r: MemoryRegistry, name: &str, (common, light, dark): (&str, &str, &str)) -> MemoryRegistry {
    let one = |r: MemoryRegistry, part: &str, text: &str| match ThemeName::parse(part) {
        Ok(part) => r.with(ThemeKind::Style, &part, text),
        Err(_) => r,
    };
    let r = one(r, name, common);
    let r = one(r, &format!("{name}.light"), light);
    one(r, &format!("{name}.dark"), dark)
}

/// The built-in themes.
pub fn builtin_registry() -> MemoryRegistry {
    add(
        MemoryRegistry::new(Origin::System),
        StyleId::Admin.name(),
        (
            include_str!("../themes/admin.css"),
            include_str!("../themes/admin.light.css"),
            include_str!("../themes/admin.dark.css"),
        ),
    )
}
