//! The ONE registration of everything a running window follows: style and scheme, language, scale, font.
//!
//! Pattern: Observer — every follower is an `fs_kernel_settings::OnChange` handed to `Settings::observe`; adding a follower is one more
//! line here. `fs-components-app`'s `follow_settings` is this with the sheet and appearance of its window.

use std::sync::Arc;

use fs_kernel_settings::{COMPACT, FONT, LANGUAGE, Settings, ShellSettings, ZOOM};

use crate::{FontFollows, LanguageFollows, ScaleFollows, SessionSurroundings, StyleFollows};

/// Registers the followers of `settings` for a window whose sheet is `css` and which starts `dark` or not; the language goes into
/// `around`. Returns the style follower.
pub fn follow_all(
    css: &str,
    dark: bool,
    settings: &Settings,
    around: &SessionSurroundings,
) -> Arc<StyleFollows> {
    let follows = Arc::new(StyleFollows::new(css, dark));
    settings.observe(follows.clone());
    // the language (`fs.shell.language`): the value the session starts with is the host's, then every change
    let language = Arc::new(LanguageFollows::new(around.clone()));
    if let Some(effective) = ShellSettings::key(LANGUAGE)
        .ok()
        .and_then(|k| settings.get(&k))
    {
        language.apply("fs.shell.language", &effective.value);
    }
    settings.observe(language);
    // the scale (`fs.look.compact`, `fs.look.zoom`): the values the window starts with, then every change
    let zoom_key = ShellSettings::key(ZOOM).ok();
    let zoom = zoom_key.and_then(|k| settings.catalog().get(&k).map(|d| d.kind.clone()));
    let scale = Arc::new(ScaleFollows::new(css, zoom));
    for which in [COMPACT, ZOOM] {
        let key = ShellSettings::key(which).ok();
        if let Some(effective) = key.and_then(|k| settings.get(&k)) {
            scale.start(&format!("fs.{}.{}", which.0, which.1), &effective.value);
        }
    }
    settings.observe(scale);
    // the font (`fs.look.font`): the declared kind is the one source of the choices; the value the window starts with, then every change
    let font_key = ShellSettings::key(FONT).ok();
    let declared = font_key
        .as_ref()
        .and_then(|k| settings.catalog().get(k).map(|d| d.kind.clone()));
    let font = Arc::new(FontFollows::new(css, declared));
    if let Some(effective) = font_key.and_then(|k| settings.get(&k)) {
        font.start("fs.look.font", &effective.value);
    }
    settings.observe(font);
    follows
}
