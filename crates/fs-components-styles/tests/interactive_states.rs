//! Every interactive class of the style sheets answers the pointer and the keyboard: a `:hover`, a `:focus` (or `:focus-visible`)
//! and an `:active` rule, drawn from theme tokens only (never a literal colour).
//!
//! Pattern: none (tests).
//!
//! The classes are read from the sheets themselves, not from a list: every CSS rule line in `crates/*/src/**/*.rs` is parsed, and a
//! class is INTERACTIVE when its base rule says `cursor: pointer` (or when its name ends in `-live`, the Craft convention for the
//! enabled look of a button; a host class `X` with `X-*-live` variants is answered by those). The Craft sheet is held to the rule at
//! once. The other sheets have an old-stock list (`interactive_states_old_stock.txt`, one class per line) that may only get shorter:
//! a class that gets its rules must leave the list, a new gap is red.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const OLD_STOCK: &str = include_str!("interactive_states_old_stock.txt");

#[derive(Default)]
struct Class {
    pointer: bool,
    locked: bool,
    /// state name -> declarations of its rules
    states: BTreeMap<String, Vec<String>>,
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = fs::read_dir(dir) else { return };
    for e in read.flatten() {
        let p = e.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Parse one line that is a whole rule of a single compound selector: `.class(:state)* { declarations }`.
fn parse_rule(line: &str) -> Option<(String, Vec<String>, String)> {
    let line = line.trim();
    if !line.starts_with('.') {
        return None;
    }
    let (sel, rest) = line.split_once('{')?;
    let decls = rest.trim_end().strip_suffix('}')?;
    let sel = sel.trim();
    if sel.contains([' ', ',', '>', '+', '~', '[']) {
        return None;
    }
    let mut parts = sel.split(':');
    let class = parts.next()?.trim_start_matches('.').to_owned();
    if class.is_empty() || class.contains('.') {
        return None;
    }
    let states = parts
        .map(|p| p.split('(').next().unwrap_or(p).to_owned())
        .collect();
    Some((class, states, decls.trim().to_owned()))
}

fn sheets() -> BTreeMap<String, Class> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for e in fs::read_dir(&crates).expect("crates dir").flatten() {
        rust_files(&e.path().join("src"), &mut files);
    }
    let mut all: BTreeMap<String, Class> = BTreeMap::new();
    for f in files {
        let text = fs::read_to_string(&f).unwrap_or_default();
        for (class, states, decls) in text.lines().filter_map(parse_rule) {
            let c = all.entry(class).or_default();
            if states.is_empty() {
                c.pointer |= decls.contains("cursor: pointer");
                c.locked |= decls.contains("cursor: default");
            } else if let Some(s) = states.iter().find(|s| *s != "not") {
                c.states.entry(s.clone()).or_default().push(decls);
            }
        }
    }
    all
}

/// The interactive classes: a pointer cursor, or a `-live` name; a locked look and a host of live variants are left out.
fn interactive(all: &BTreeMap<String, Class>) -> BTreeSet<String> {
    all.iter()
        .filter(|(n, c)| {
            let live = n.ends_with("-live");
            let hosts_live = all
                .keys()
                .any(|k| k.starts_with(&format!("{n}-")) && k.ends_with("-live"));
            (c.pointer || live) && !c.locked && !hosts_live
        })
        .map(|(n, _)| n.clone())
        .collect()
}

/// The three answers a class owes; each is the first state of the group that the sheet has.
const GROUPS: [(&str, &[&str]); 3] = [
    ("hover", &["hover"]),
    ("focus", &["focus", "focus-visible"]),
    ("pressed", &["active"]),
];

fn missing(c: &Class) -> Vec<&'static str> {
    GROUPS
        .iter()
        .filter(|(_, names)| !names.iter().any(|n| c.states.contains_key(*n)))
        .map(|(g, _)| *g)
        .collect()
}

/// A literal colour in a declaration of a colour property: no `var(--`, or a hex / function colour.
fn literal_colour(decls: &str) -> Option<String> {
    for d in decls.split(';').map(str::trim).filter(|d| !d.is_empty()) {
        let (prop, value) = d.split_once(':')?;
        let colour = ["color", "background", "shadow", "fill", "stroke"]
            .iter()
            .any(|k| prop.contains(k));
        if colour
            && (!value.contains("var(--")
                || value.contains('#')
                || value.contains("rgb")
                || value.contains("hsl"))
        {
            return Some(d.to_owned());
        }
    }
    None
}

fn old_stock() -> BTreeSet<String> {
    OLD_STOCK
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_sheets_have_interactive_classes_to_hold() {
    let all = sheets();
    let set = interactive(&all);
    assert!(
        set.len() > 40,
        "only {} interactive classes found: the reader of the sheets broke",
        set.len()
    );
    for c in [
        "craft-tab",
        "craft-link",
        "craft-nav-item",
        "craft-btn-line-live",
        "fs-tab",
    ] {
        assert!(set.contains(c), "{c} is not seen as interactive");
    }
    assert!(
        !set.contains("craft-btn"),
        "a host of live variants is answered by them"
    );
    assert!(
        !set.contains("craft-btn-off") && !set.contains("craft-nav-off"),
        "a locked look is flat"
    );
}

#[test]
fn every_craft_class_has_hover_focus_and_pressed_rules() {
    let all = sheets();
    let mut gaps = Vec::new();
    for n in interactive(&all).iter().filter(|n| n.starts_with("craft-")) {
        let m = missing(&all[n]);
        if !m.is_empty() {
            gaps.push(format!(".{n} lacks {}", m.join(", ")));
        }
    }
    assert!(
        gaps.is_empty(),
        "Craft classes without their states:\n{}",
        gaps.join("\n")
    );
}

#[test]
fn the_other_sheets_gaps_are_the_old_stock_and_it_only_shrinks() {
    let all = sheets();
    let stock = old_stock();
    let gaps: BTreeSet<String> = interactive(&all)
        .into_iter()
        .filter(|n| !n.starts_with("craft-") && !missing(&all[n]).is_empty())
        .collect();
    let new: Vec<_> = gaps.difference(&stock).collect();
    assert!(
        new.is_empty(),
        "interactive classes without hover/focus/pressed rules (new gap): {new:?}"
    );
    let healed: Vec<_> = stock.difference(&gaps).collect();
    assert!(
        healed.is_empty(),
        "these classes are complete now: remove them from interactive_states_old_stock.txt: {healed:?}"
    );
}

#[test]
fn the_state_rules_of_an_interactive_class_use_theme_tokens_only() {
    let all = sheets();
    let mut bad = Vec::new();
    for n in interactive(&all) {
        for (state, rules) in &all[&n].states {
            for r in rules {
                if let Some(d) = literal_colour(r) {
                    bad.push(format!(".{n}:{state} {{ {d} }}"));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "a state rule without a theme token:\n{}",
        bad.join("\n")
    );
}

/// Every `var(--x)` of a state rule of an interactive Craft class names a token a theme defines (`theme_tokens::is_known`, a control
/// token or a Craft token), so no state is drawn from an unset variable. The other sheets are held later (card: `.fs-plan-card`,
/// `.fs-rd-hit` use `--surface-elevated` and `.fs-seg-item` uses `--secondary-hover`, which this list does not know).
#[test]
fn the_state_rules_use_only_tokens_a_theme_defines() {
    use fs_components_styles::styles::control_tokens::{CRAFT_TOKENS, NAMES};
    use fs_components_styles::theme_tokens::is_known;
    let all = sheets();
    let mut bad = Vec::new();
    for n in interactive(&all)
        .into_iter()
        .filter(|n| n.starts_with("craft-"))
    {
        for (state, rules) in &all[&n].states {
            for r in rules {
                for part in r.split("var(--").skip(1) {
                    let name = format!(
                        "--{}",
                        part.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                            .next()
                            .unwrap_or("")
                    );
                    let known = is_known(&name)
                        || NAMES.contains(&name.trim_start_matches("--"))
                        || CRAFT_TOKENS.contains(&format!("{name}:"));
                    if !known {
                        bad.push(format!(".{n}:{state} uses {name}"));
                    }
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "tokens no theme defines:\n{}",
        bad.join("\n")
    );
}

/// A focus outline takes its width and offset from the focus tokens, never a literal. The Craft sheet is held at once; the other
/// sheets are the old stock (`focus_tokens_old_stock.txt`, one class per line) that may only get shorter.
#[test]
fn a_focus_outline_uses_the_focus_tokens() {
    let stock: BTreeSet<String> = include_str!("focus_tokens_old_stock.txt")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect();
    let all = sheets();
    let mut literal = BTreeSet::new();
    for n in interactive(&all) {
        for (state, rules) in &all[&n].states {
            if !state.starts_with("focus") {
                continue;
            }
            for r in rules {
                if (r.contains("outline-width") && !r.contains("var(--fs-focus-width)"))
                    || (r.contains("outline-offset") && !r.contains("var(--fs-focus-offset)"))
                {
                    literal.insert(n.clone());
                }
            }
        }
    }
    let new: Vec<_> = literal.difference(&stock).collect();
    let healed: Vec<_> = stock.difference(&literal).collect();
    assert!(
        new.is_empty(),
        "focus outline with a literal width or offset (use --fs-focus-width / --fs-focus-offset): {new:?}"
    );
    assert!(
        healed.is_empty(),
        "these classes use the focus tokens now: remove them from focus_tokens_old_stock.txt: {healed:?}"
    );
}

/// A style without the focus tokens of its own still draws a focus ring: the two tokens a `:focus` outline reads have a default in
/// the control tokens (every bundle carries them), not only in one theme file.
#[test]
fn the_focus_tokens_have_a_default_in_every_bundle() {
    use fs_components_styles::styles::control_tokens::{NAMES, TOKENS};
    for name in ["fs-focus-width", "fs-focus-offset"] {
        assert!(
            NAMES.contains(&name),
            "{name} is not in the control token names"
        );
        assert!(
            TOKENS.contains(&format!("--{name}:")),
            "--{name} has no default in the control tokens"
        );
    }
}
