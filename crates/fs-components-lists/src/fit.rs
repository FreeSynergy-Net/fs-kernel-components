//! How wide the columns of `table` and `grid` are, so that no word is broken in the middle.
//!
//! Pattern: Value Object (made once from the words of the table, then asked per column). The arithmetic is the automatic table layout
//! of CSS 2.1 §17.5.2.2: a column needs its longest word and would like its longest line. Where even the words do not all fit, the
//! narrow columns stay whole, the wide ones share what is left and their words end in an ellipsis (`fit_text`).

use crate::list_view::{FONT_SIZE, fit_weighted, width_of};

/// What a cell takes beside its words, as the style sheets of `table` and `grid` say it (padding left and right, the edge of the
/// cursor) and a little air.
const CELL_EDGES: f32 = 30.0;
/// The words are measured as the chosen row draws them (the heaviest of the body cells), so choosing a row breaks no word.
const WEIGHT: u16 = 600;

/// The widths of the columns of one table, in pixels.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Columns {
    widths: Vec<f32>,
    lead: f32,
}

impl Columns {
    /// The columns of a table with these heads and rows in `room` pixels; `lead` is what the first column keeps free beside its words
    /// (the mark of an actor), `0` for none.
    pub(crate) fn of<'a>(
        heads: impl Iterator<Item = &'a str>,
        rows: &[&[String]],
        lead: f32,
        room: f32,
    ) -> Self {
        let (needs, wishes): (Vec<f32>, Vec<f32>) = heads
            .enumerate()
            .map(|(c, head)| {
                let cells = rows.iter().filter_map(|r| r.get(c)).map(String::as_str);
                let lines = std::iter::once(head).chain(cells).flat_map(str::lines);
                let aside = if c == 0 { lead } else { 0.0 };
                lines.fold((0.0_f32, 0.0_f32), |(need, wish), line| {
                    let word = line.split_whitespace().map(wide).fold(0.0, f32::max);
                    (
                        need.max(word + CELL_EDGES + aside),
                        wish.max(wide(line) + CELL_EDGES + aside),
                    )
                })
            })
            .unzip();
        Self {
            widths: share(&needs, &wishes, room),
            lead,
        }
    }

    /// The width of column `c`.
    pub(crate) fn width(&self, c: usize) -> f32 {
        self.widths.get(c).copied().unwrap_or_default()
    }

    /// `words` as column `c` shows them: every word that is wider than the column ends in an ellipsis; `marked` = a mark stands
    /// beside them.
    pub(crate) fn words(&self, c: usize, words: &str, marked: bool) -> String {
        let room = self.width(c) - if marked { self.lead } else { 0.0 };
        words
            .split('\n')
            .map(|line| {
                line.split(' ')
                    .map(|word| fit_weighted(word, room - CELL_EDGES, FONT_SIZE, WEIGHT))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn wide(text: &str) -> f32 {
    width_of(text, FONT_SIZE, WEIGHT)
}

/// `room` shared among columns that need `needs` and would like `wishes` (one of each per column, a wish is never below its need).
pub(crate) fn share(needs: &[f32], wishes: &[f32], room: f32) -> Vec<f32> {
    let (need, wish): (f32, f32) = (needs.iter().sum(), wishes.iter().sum());
    #[allow(clippy::cast_precision_loss)]
    let count = needs.len() as f32;
    if wish <= room {
        return wishes.iter().map(|w| w + (room - wish) / count).collect();
    }
    if need <= room {
        // wish > room >= need, so the divisor is above zero
        let part = (room - need) / (wish - need);
        return needs
            .iter()
            .zip(wishes)
            .map(|(n, w)| n + (w - n) * part)
            .collect();
    }
    let mut order: Vec<usize> = (0..needs.len()).collect();
    order.sort_by(|&a, &b| needs[a].total_cmp(&needs[b]));
    let mut widths = vec![0.0; needs.len()];
    let (mut left, mut open) = (room, count);
    for c in order {
        widths[c] = needs[c].min(left / open);
        left -= widths[c];
        open -= 1.0;
    }
    widths
}
