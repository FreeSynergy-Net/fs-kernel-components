//! The order of priority for the columns of a table that is too narrow for its words, and the wrap of a cell.
//!
//! Pattern: Strategy (a pure function of the asks and the [`FitRules`]; the narrow-whole share is the fallback).

use crate::fit::{breaks, narrow_whole, wide};
use crate::fit_rules::FitRules;

/// The ellipsis that ends a text cut after its last line.
const ELLIPSIS: char = '\u{2026}';

/// Not even the floors fit: the order of priority. The flexible column (the most text) takes what the others leave, at least
/// `flex_least`; the others keep their natural width up to `keep_up_to`, and give it up toward their whole words when the flexible
/// one needs the room; where that is not enough the last columns are dropped (`may_drop`), else the narrow ones stay whole and the
/// wide ones share what is left.
pub(crate) fn by_priority(
    floors: &[f32],
    wishes: &[f32],
    room: f32,
    rules: &FitRules,
    may_drop: bool,
) -> Vec<f32> {
    let n = floors.len();
    let flex = (0..n).fold(0, |best, c| if wishes[c] > wishes[best] { c } else { best });
    let flex_least = rules.flex_least.min(wishes[flex]);
    let natural = |c: usize| floors[c].max(wishes[c].min(rules.keep_up_to));
    let mut shown = vec![true; n];
    loop {
        let others: Vec<usize> = (0..n).filter(|&c| shown[c] && c != flex).collect();
        let nat: f32 = others.iter().map(|&c| natural(c)).sum();
        let low: f32 = others.iter().map(|&c| floors[c]).sum();
        if room - low >= flex_least {
            // 1 = every other column at its natural width, 0 = at its whole words
            let part = if room - nat >= flex_least {
                1.0
            } else {
                (room - flex_least - low) / (nat - low)
            };
            let mut widths = vec![0.0; n];
            for &c in &others {
                widths[c] = floors[c] + (natural(c) - floors[c]) * part;
            }
            widths[flex] = room - others.iter().map(|&c| widths[c]).sum::<f32>();
            return widths;
        }
        let last = (rules.keep_first..n)
            .rev()
            .find(|&c| shown[c] && c != flex)
            .filter(|_| may_drop);
        let Some(last) = last else {
            let kept: Vec<usize> = (0..n).filter(|&c| shown[c]).collect();
            let narrow = narrow_whole(&kept.iter().map(|&c| floors[c]).collect::<Vec<_>>(), room);
            let mut widths = vec![0.0; n];
            for (c, w) in kept.into_iter().zip(narrow) {
                widths[c] = w;
            }
            return widths;
        };
        shown[last] = false;
    }
}

/// `line` as a cell of `room` pixels shows it: wrapped at word boundaries (as the toolkit wraps), and when it needs more than
/// `max_lines` lines, cut after the last word that fits the last line, with an ellipsis. A line that fits is returned as it is.
pub(crate) fn wrapped(line: &str, room: f32, max_lines: usize) -> String {
    let words: Vec<&str> = line.split(breaks).filter(|w| !w.is_empty()).collect();
    let mut lines: Vec<String> = Vec::new();
    for word in &words {
        match lines.last_mut() {
            Some(last) if wide(&format!("{last} {word}")) <= room => {
                last.push(' ');
                last.push_str(word);
            }
            _ => lines.push((*word).to_owned()),
        }
    }
    if lines.len() <= max_lines {
        return line.to_owned();
    }
    lines.truncate(max_lines);
    let mut last = lines.pop().unwrap_or_default();
    while wide(&format!("{last}{ELLIPSIS}")) > room && last.contains(' ') {
        last.truncate(last.rfind(' ').unwrap_or(0));
    }
    lines.push(format!("{last}{ELLIPSIS}"));
    lines.join(" ")
}
