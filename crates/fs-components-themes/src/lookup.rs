//! The built-in style with an id, Admin included.
//!
//! Pattern: Registry – the four Rust-table styles come from `fs-components-styles` (`table_style`), Admin is built here from its CSS
//! file, because reading CSS is Blinc's parser and `fs-components-styles` (so `fs-components-form`) carries no Blinc.

use std::sync::OnceLock;

use fs_components_styles::{Style, StyleCatalog, StyleId, table_style};

use crate::theme_builtin::builtin_registry;
use crate::theme_css::read_from;

/// The built-in style with this id.
///
/// # Panics
/// When the built-in theme file `themes/admin.css` does not read (a test keeps it readable).
pub fn style(id: StyleId) -> &'static Style {
    table_style(id).unwrap_or_else(admin)
}

/// Admin: the one whose rules are CSS files already.
fn admin() -> &'static Style {
    static ADMIN: OnceLock<Style> = OnceLock::new();
    ADMIN.get_or_init(|| {
        read_from(&builtin_registry(), StyleId::Admin.name(), None)
            .expect("the built-in theme file admin.css reads")
    })
}

/// The styles built in (all five, Admin included).
#[derive(Debug, Clone, Copy, Default)]
pub struct Builtin;

impl StyleCatalog for Builtin {
    fn get(&self, id: StyleId) -> Option<&Style> {
        Some(style(id))
    }
}
