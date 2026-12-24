//! How wide the columns of `table` and `grid` are, so that no word is broken in the middle.
//!
//! Pattern: Value Object (made once from the words of the table, then asked per column). The arithmetic is the automatic table layout
//! of CSS 2.1 §17.5.2.2: a column needs its longest word and would like its longest line; room beyond the needs goes where the most
//! text is. The words of the records come before the words of the head: where not all fit, a head is cut first. Where even the words of
//! the records do not all fit, the ORDER OF PRIORITY decides ([`FitRules`], data `data/columns.toml`, section `fit`): the column with the most
//! text (the flexible one, e.g. a short description) takes what is left and wraps at word boundaries in at most `max_lines` lines
//! (only then an ellipsis, at a word end); every other column keeps its natural width up to `keep_up_to`; when the flexible column
//! would get less than `flex_least`, the last columns (never the first `keep_first`) are dropped, a table without them still has
//! their values in the record. A word is cut only where no column can give width; a cut word ends in an ellipsis.

use blinc_theme::{SpacingToken, SpacingTokens, ThemeState, TypographyTokens};

use crate::fit_priority::{by_priority, wrapped};
use crate::fit_rules::FitRules;
use crate::list_view::{fit_weighted, width_of};

/// The edge of the cursor of a grid cell (both sides, as its style sheet says it) and a little air.
const EDGE_AND_AIR: f32 = 6.0;
/// A column that is exactly as wide as its word must not cut it by the rounding of the sums.
const ROUNDING: f32 = 0.5;
/// The words are measured as the chosen row draws them (the heaviest of the body cells), so choosing a row breaks no word. A test holds
/// the style sheets of `table` and `grid` to this number.
pub(crate) const WEIGHT: u16 = 600;
/// The words of a head are measured as the head draws them (`font-weight: 700` of `.fs-table-headcell-text` and `.fs-grid-headcell-text`;
/// a test holds both style sheets to this number), so a head wraps or is cut by its own width and not by a lighter one.
pub(crate) const HEAD_WEIGHT: u16 = 700;

/// The widths of the columns of one table, in pixels (`0` = the column is dropped).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Columns {
    widths: Vec<f32>,
    lead: f32,
    edges: f32,
    rules: FitRules,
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
        Self::made(heads, rows, lead, room, false)
    }

    /// The same, but a column that cannot get its place by the priority rule may be dropped ([`Columns::dropped`]).
    pub(crate) fn of_dropping<'a>(
        heads: impl Iterator<Item = &'a str>,
        rows: &[&[String]],
        lead: f32,
        room: f32,
    ) -> Self {
        Self::made(heads, rows, lead, room, true)
    }

    fn made<'a>(
        heads: impl Iterator<Item = &'a str>,
        rows: &[&[String]],
        lead: f32,
        room: f32,
        may_drop: bool,
    ) -> Self {
        let rules = FitRules::standard();
        let edges = cell_edges();
        let asks: Vec<Ask> = heads
            .enumerate()
            .map(|(c, head)| {
                let aside = edges + if c == 0 { lead } else { 0.0 };
                let cells = rows.iter().filter_map(|r| r.get(c)).map(String::as_str);
                Ask::of(head, cells).beside(aside)
            })
            .collect();
        let floors: Vec<f32> = asks.iter().map(|a| a.floor).collect();
        let needs: Vec<f32> = asks.iter().map(|a| a.need).collect();
        let wishes: Vec<f32> = asks.iter().map(|a| a.wish).collect();
        Self {
            widths: shared(&floors, &needs, &wishes, room, &rules, may_drop),
            lead,
            edges,
            rules,
        }
    }

    /// Columns of exactly these widths (`0` = dropped), for tests of what a table makes of a dropped column.
    #[cfg(test)]
    pub(crate) fn fixed(widths: Vec<f32>) -> Self {
        Self {
            widths,
            lead: 0.0,
            edges: 0.0,
            rules: FitRules::standard(),
        }
    }

    /// Column `c` is dropped (it has no width): its values are in the record, not in this table.
    pub(crate) fn dropped(&self, c: usize) -> bool {
        self.widths.get(c).is_some_and(|w| *w <= 0.0)
    }

    /// The widths as a name for the live region that draws them: the region is drawn again whenever the measure changed (a region
    /// keeps what it drew until its name or its state changes, so a width that changed without a state would leave the old measure).
    pub(crate) fn measure_key(&self) -> String {
        self.widths
            .iter()
            .map(|w| format!("{:x}", w.to_bits()))
            .collect::<Vec<_>>()
            .join("-")
    }

    /// The width of column `c`.
    pub(crate) fn width(&self, c: usize) -> f32 {
        self.widths.get(c).copied().unwrap_or_default()
    }

    /// The head `label` as column `c` shows it: one line, as it is when it fits, else cut with an ellipsis (a head never wraps).
    pub(crate) fn head(&self, c: usize, label: &str) -> String {
        fit_weighted(
            label,
            self.width(c) - self.edges + ROUNDING,
            text_size(),
            HEAD_WEIGHT,
        )
    }

    /// `words` as column `c` shows them: every word that is wider than the column ends in an ellipsis; `marked` = a mark stands
    /// beside them.
    pub(crate) fn words(&self, c: usize, words: &str, marked: bool) -> String {
        let room = self.width(c) - if marked { self.lead } else { 0.0 };
        let text_room = room - self.edges + ROUNDING;
        words
            .split('\n')
            .map(|line| {
                let line = &wrapped(line, text_room, self.rules.max_lines);
                line.split_inclusive(breaks)
                    .map(|piece| {
                        let word = piece.trim_end_matches(breaks);
                        let cut =
                            fit_weighted(word, room - self.edges + ROUNDING, text_size(), WEIGHT);
                        cut + &piece[word.len()..]
                    })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// The size the text of a cell is drawn at: `--text-sm` of the theme that is on (the style sheets of `table` and `grid` say so), the
/// default token when no theme is on. Measured at this size, a theme with another size moves no cut.
fn text_size() -> f32 {
    ThemeState::try_get().map_or_else(
        || TypographyTokens::default().text_sm,
        |t| t.typography().text_sm,
    )
}

/// What a cell takes beside its words: its padding left and right (`--space-3` in the style sheets of `table` and `grid`, from the
/// theme that is on) and the edge.
fn cell_edges() -> f32 {
    let token = SpacingToken::Space3;
    let padding = ThemeState::try_get().map_or_else(
        || SpacingTokens::default().get(token),
        |theme| theme.spacing_value(token),
    );
    2.0 * padding + EDGE_AND_AIR
}

/// Where a line may be broken: white space, but not the spaces that forbid it (Unicode line breaking, class GL). The ONE rule of
/// what a word is, for measuring and for cutting.
pub(crate) fn breaks(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}')
}

/// What one column asks for: `floor` keeps the words of the records whole, `need` those of the head too, `wish` every line.
#[derive(Clone, Copy, Debug, Default)]
struct Ask {
    floor: f32,
    need: f32,
    wish: f32,
}

impl Ask {
    fn of<'a>(head: &str, cells: impl Iterator<Item = &'a str>) -> Self {
        let mut ask = Self::default();
        for line in cells.flat_map(str::lines) {
            ask.floor = ask.floor.max(longest_word(line));
            ask.wish = ask.wish.max(wide(line));
        }
        // a head never wraps (one line, cut by an ellipsis only when its column is truly too narrow): its whole width is its need
        ask.need = ask.floor.max(wide_in(head, HEAD_WEIGHT));
        ask.wish = ask.wish.max(ask.need);
        ask
    }

    /// The same with `aside` pixels beside the words.
    fn beside(self, aside: f32) -> Self {
        Self {
            floor: self.floor + aside,
            need: self.need + aside,
            wish: self.wish + aside,
        }
    }
}

fn longest_word(line: &str) -> f32 {
    line.split(breaks).map(wide).fold(0.0, f32::max)
}

pub(crate) fn wide(text: &str) -> f32 {
    wide_in(text, WEIGHT)
}

fn wide_in(text: &str, weight: u16) -> f32 {
    width_of(text, text_size(), weight)
}

/// `room` shared among columns with these floors, needs and wishes (one of each per column; floor <= need <= wish).
#[cfg(test)]
pub(crate) fn share(floors: &[f32], needs: &[f32], wishes: &[f32], room: f32) -> Vec<f32> {
    shared(floors, needs, wishes, room, &FitRules::standard(), false)
}

fn shared(
    floors: &[f32],
    needs: &[f32],
    wishes: &[f32],
    room: f32,
    rules: &FitRules,
    may_drop: bool,
) -> Vec<f32> {
    let [floor, need, wish]: [f32; 3] = [floors, needs, wishes].map(|w| w.iter().sum());
    if wish <= room {
        // what is left over goes where the most text is
        return wishes.iter().map(|w| w * room / wish.max(1.0)).collect();
    }
    if need <= room {
        return between(needs, wishes, (room - need) / (wish - need));
    }
    if floor <= room {
        return between(floors, needs, (room - floor) / (need - floor));
    }
    by_priority(floors, wishes, room, rules, may_drop)
}

/// The widths `part` (0 to 1) of the way from `low` to `high`.
fn between(low: &[f32], high: &[f32], part: f32) -> Vec<f32> {
    low.iter()
        .zip(high)
        .map(|(l, h)| l + (h - l) * part)
        .collect()
}

/// Not even the floors fit: the narrow columns stay whole, the wide ones share what is left.
pub(crate) fn narrow_whole(floors: &[f32], room: f32) -> Vec<f32> {
    let mut order: Vec<usize> = (0..floors.len()).collect();
    order.sort_by(|&a, &b| floors[a].total_cmp(&floors[b]));
    let mut widths = vec![0.0; floors.len()];
    #[allow(clippy::cast_precision_loss)]
    let (mut left, mut open) = (room, floors.len() as f32);
    for c in order {
        widths[c] = floors[c].min(left / open);
        left -= widths[c];
        open -= 1.0;
    }
    widths
}
