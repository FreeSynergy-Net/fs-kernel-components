//! Helpers of the interactive-states kit: the sheets read from the sources and the questions asked of them.
//!
//! Pattern: none (tests).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub const OLD_STOCK: &str = include_str!("../interactive_states_old_stock.txt");

#[derive(Default)]
pub struct Class {
    pub pointer: bool,
    pub locked: bool,
    /// state name -> declarations of its rules
    pub states: BTreeMap<String, Vec<String>>,
}

pub fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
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
pub fn parse_rule(line: &str) -> Option<(String, Vec<String>, String)> {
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

pub fn sheets() -> BTreeMap<String, Class> {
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
pub fn interactive(all: &BTreeMap<String, Class>) -> BTreeSet<String> {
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
pub const GROUPS: [(&str, &[&str]); 3] = [
    ("hover", &["hover"]),
    ("focus", &["focus", "focus-visible"]),
    ("pressed", &["active"]),
];

pub fn missing(c: &Class) -> Vec<&'static str> {
    GROUPS
        .iter()
        .filter(|(_, names)| !names.iter().any(|n| c.states.contains_key(*n)))
        .map(|(g, _)| *g)
        .collect()
}

/// A literal colour in a declaration of a colour property: no `var(--`, or a hex / function colour.
pub fn literal_colour(decls: &str) -> Option<String> {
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

pub fn old_stock() -> BTreeSet<String> {
    OLD_STOCK
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}
