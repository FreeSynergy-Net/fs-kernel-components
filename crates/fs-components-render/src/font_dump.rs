//! `FS_FONT_DUMP=1`: what face a window's texts are drawn in, one line per text and weight, on standard error.
//!
//! Pattern: Observer hook (the window's build closure reports each build; the first lines are the frame 0 and the first rebuilds, among
//! them the one after the first pointer event). OFF unless the variable is set: one environment check per call, nothing printed, no
//! file. Two kinds of text are asked, as the toolkit asks for them: `family-text` (the theme's own sans stack: table cells, headers) and
//! `generic-text` (no family of its own: `system-ui`, e.g. a detail pane body). Line shape:
//! `fs-font-dump moment=<m> text=<kind> weight=<w> id=<id> family=<name> style=<style> variation=<wght|none> generation=<n>`.

use std::sync::atomic::{AtomicUsize, Ordering};

use blinc_text::{GenericFont, global_font_registry};

/// The variable that switches the dump on.
pub const VARIABLE: &str = "FS_FONT_DUMP";

/// The builds that are dumped (the first is frame 0); later ones stay quiet so a long run does not fill the terminal.
const BUILDS: usize = 6;

/// The weights asked (a normal cell, a selected row, a header).
const WEIGHTS: [u16; 3] = [400, 600, 700];

static SEEN: AtomicUsize = AtomicUsize::new(0);

/// The dump lines of `moment`: for each kind of text and weight the face the toolkit resolves now, and the registry's generation.
pub fn lines(moment: &str) -> Vec<String> {
    let stack = crate::first_paint::window_stack();
    let registry = global_font_registry();
    let Ok(mut registry) = registry.lock() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (kind, family) in [
        ("family-text", Some(stack.as_str())),
        ("generic-text", None),
    ] {
        for weight in WEIGHTS {
            let face = registry.resolve_styled(family, GenericFont::System, weight, false);
            let generation = registry.generation();
            let line = match face {
                Some(f) => format!(
                    "fs-font-dump moment={moment} text={kind} weight={weight} id={} family={} style={:?} variation={} generation={generation}",
                    f.id(),
                    f.family_name().replace(' ', "_"),
                    f.weight(),
                    f.variation_weight()
                        .map_or_else(|| "none".to_owned(), |w| w.to_string()),
                ),
                None => format!(
                    "fs-font-dump moment={moment} text={kind} weight={weight} id=none generation={generation}"
                ),
            };
            out.push(line);
        }
    }
    out
}

/// Writes [`lines`] to `out` when `FS_FONT_DUMP` is set, for the first builds of a window (`frame0`, `build2` ...); returns how many
/// lines were written (0 when the variable is not set or the builds are used up).
pub fn write_if_enabled(out: &mut dyn std::io::Write) -> usize {
    if std::env::var_os(VARIABLE).is_none() {
        return 0;
    }
    let n = SEEN.fetch_add(1, Ordering::Relaxed);
    if n >= BUILDS {
        return 0;
    }
    let moment = if n == 0 {
        "frame0".to_owned()
    } else {
        format!("build{}", n + 1)
    };
    let lines = lines(&moment);
    for line in &lines {
        let _ = writeln!(out, "{line}");
    }
    lines.len()
}

/// [`write_if_enabled`] on standard error: what the window's build closure calls.
pub fn dump_if_enabled() {
    write_if_enabled(&mut std::io::stderr());
}
