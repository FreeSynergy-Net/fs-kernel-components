//! The lines a text is drawn in.
//!
//! Pattern: Strategy-free helper (pure functions) – a text is cut into lines that fit a width at a font size; more lines than
//! room are cut off and the last visible line ends with the ellipsis of the data, so text never overflows its item.

use blinc_layout::text_measure::{
    TextLayoutOptions, line_height_px, measure_text_with_options, text_line_spans,
};

/// The width of `words` on one line.
fn width_of(words: &str, size: f32) -> f32 {
    measure_text_with_options(words, size, &TextLayoutOptions::new()).width
}

/// `line` cut (at a letter) until it and the `ellipsis` fit `width`; a line that fits is unchanged.
fn clipped(line: &str, ellipsis: &str, size: f32, width: f32) -> String {
    if width_of(line, size) <= width {
        return line.to_owned();
    }
    let chars: Vec<char> = line.chars().collect();
    let cut = |count: usize| {
        chars[..count]
            .iter()
            .collect::<String>()
            .trim_end()
            .to_owned()
            + ellipsis
    };
    // The most letters that still fit: a binary search (a longer cut is never narrower).
    let (mut low, mut high) = (0, chars.len());
    let mut best = None;
    while low < high {
        let mid = low + (high - low) / 2;
        if width_of(&cut(mid), size) <= width {
            best = Some(mid);
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    best.map_or_else(String::new, cut)
}

/// The simple way, one measure per letter from the end: what the search must equal.
#[cfg(test)]
fn clipped_by_loop(line: &str, ellipsis: &str, size: f32, width: f32) -> String {
    if width_of(line, size) <= width {
        return line.to_owned();
    }
    let mut kept: Vec<char> = line.chars().collect();
    while !kept.is_empty() {
        kept.pop();
        let text: String = kept.iter().collect::<String>().trim_end().to_owned() + ellipsis;
        if width_of(&text, size) <= width {
            return text;
        }
    }
    String::new()
}

/// The height of one line at `size` (what the layout steps by).
pub(super) fn line_height(size: f32, share: f32) -> f32 {
    line_height_px(size, &TextLayoutOptions::new().with_line_height(share))
}

/// `words` as at most `most` lines no wider than `width` at `size`: wrapped at spaces; when it does not fit, the last line ends
/// with `ellipsis`.
pub(super) fn fitted(
    words: &str,
    size: f32,
    width: f32,
    most: usize,
    ellipsis: &str,
) -> Vec<String> {
    if most == 0 || width <= 0.0 || words.is_empty() {
        return Vec::new();
    }
    let options = TextLayoutOptions::new().with_max_width(width);
    let mut lines: Vec<String> = text_line_spans(words, size, &options)
        .iter()
        .map(|span| words[span.start..span.end].trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect();
    let cut = lines.len() > most;
    lines.truncate(most);
    let last = lines.len().saturating_sub(1);
    for (at, line) in lines.iter_mut().enumerate() {
        if cut && at == last {
            let more = format!("{line}{ellipsis}");
            *line = clipped(&more, ellipsis, size, width);
            if !line.ends_with(ellipsis) {
                *line = clipped(&(line.clone() + "  "), ellipsis, size, width);
            }
        } else {
            *line = clipped(line, ellipsis, size, width);
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::{clipped, fitted};

    #[test]
    fn a_line_that_fits_is_unchanged_and_one_that_does_not_ends_with_the_ellipsis() {
        assert_eq!(clipped("Plan", "…", 14.0, 500.0), "Plan");
        let cut = clipped("Plan the release of everything", "…", 14.0, 60.0);
        assert!(cut.ends_with('…') && cut.len() < 30, "{cut}");
    }

    #[test]
    fn the_binary_search_gives_what_the_simple_loop_gives() {
        let line = "Write and publish the release notes for every package";
        for width in [0.0, 5.0, 12.0, 40.0, 75.0, 120.0, 200.0, 400.0, 900.0] {
            assert_eq!(
                clipped(line, "…", 14.0, width),
                super::clipped_by_loop(line, "…", 14.0, width),
                "{width}"
            );
        }
    }

    #[test]
    fn more_lines_than_room_are_cut_and_the_last_one_shows_it() {
        let lines = fitted(
            "one two three four five six seven eight nine ten",
            14.0,
            80.0,
            2,
            "…",
        );
        assert_eq!(lines.len(), 2);
        assert!(lines[1].ends_with('…'), "{lines:?}");
    }

    #[test]
    fn no_room_means_no_lines() {
        assert_eq!(fitted("text", 14.0, 80.0, 0, "…"), Vec::<String>::new());
        assert_eq!(fitted("text", 14.0, 0.0, 2, "…"), Vec::<String>::new());
    }
}
