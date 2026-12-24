//! The widths of the columns.
//!
//! Pattern: none — checks of pure functions.
//!
//! Tests: the three cases of the sharing (all wishes fit, only the words fit, not even the words fit) and the cut of a word.

use crate::fit::{Columns, share};
use crate::fit_rules::FitRules;

fn near(got: &[f32], want: &[f32]) {
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() < 0.01, "{got:?} instead of {want:?}");
    }
}

#[test]
fn what_is_left_over_the_wishes_goes_where_the_most_text_is() {
    let got = share(&[50.0, 60.0], &[50.0, 60.0], &[150.0, 50.0], 400.0);
    near(&got, &[300.0, 100.0]);
}

#[test]
fn every_column_keeps_its_longest_word_and_the_rest_goes_to_who_wishes_more() {
    let got = share(&[100.0, 100.0], &[100.0, 100.0], &[100.0, 300.0], 300.0);
    near(&got, &[100.0, 200.0]);
}

#[test]
fn a_head_is_cut_before_a_word_of_a_record() {
    let got = share(&[100.0, 50.0], &[100.0, 150.0], &[100.0, 400.0], 200.0);
    near(&got, &[100.0, 100.0]);
}

#[test]
fn where_the_words_do_not_fit_the_narrow_column_stays_whole() {
    let floors = [40.0, 300.0, 100.0];
    near(
        &share(&floors, &floors, &floors, 340.0),
        &[40.0, 200.0, 100.0],
    );
}

#[test]
fn what_is_measured_as_one_word_is_cut_as_one_word() {
    let cells = ["ab\tcd".to_owned(), "x\u{a0}y".to_owned()];
    let columns = Columns::of(["h", "h"].into_iter(), &[&cells], 0.0, 400.0);
    assert_eq!(columns.words(0, &cells[0], false), cells[0]);
    assert_eq!(columns.words(1, &cells[1], false), cells[1]);
}

#[test]
fn a_word_wider_than_its_column_ends_in_an_ellipsis_and_the_others_stay() {
    let long = "x".repeat(200);
    let cells = [format!("ab {long}\ncd"), "ab".to_owned()];
    let columns = Columns::of(["h", "h"].into_iter(), &[&cells], 0.0, 200.0);
    let shown = columns.words(0, &cells[0], false);
    assert!(shown.starts_with("ab x"), "{shown}");
    assert!(shown.ends_with("\u{2026}\ncd"), "{shown}");
    assert!(columns.width(0) > columns.width(1));
}

fn offer() -> (Vec<&'static str>, Vec<Vec<String>>) {
    let row = |n: &str, d: &str, v: &str, s: &str| [n, d, v, s].map(str::to_owned).to_vec();
    (
        vec!["Name", "Short description", "Version", "Source"],
        vec![
            row(
                "Installer",
                "Working version: Install, update and remove programs",
                "0.0.4",
                "freesynergy",
            ),
            row(
                "People",
                "Working version: People and their contact data",
                "0.0.20",
                "freesynergy",
            ),
            row(
                "Calendar",
                "Working version: Calendar and appointments of groups",
                "0.0.10",
                "freesynergy",
            ),
        ],
    )
}

#[test]
fn the_shipped_fit_rules_are_data() {
    let rules = FitRules::standard();
    assert_eq!(rules.max_lines, 3);
    assert_eq!(rules.keep_first, 1);
    assert!(FitRules::parse("[fit]\nkeep_up_to = 1").is_none());
}

#[test]
fn the_flexible_column_takes_what_the_others_leave_and_the_others_stay_whole() {
    // not even the floors fit: name 100, text 200 (longest word 150), version 60
    let got = share(
        &[100.0, 150.0, 60.0],
        &[100.0, 150.0, 60.0],
        &[100.0, 600.0, 60.0],
        320.0,
    );
    near(&got, &[100.0, 160.0, 60.0]);
}

#[test]
fn a_wide_other_column_keeps_its_natural_width_only_up_to_the_bound() {
    let rules = FitRules::standard();
    let floors = [50.0, 300.0, 50.0];
    let wishes = [rules.keep_up_to * 3.0, 900.0, 80.0];
    let got = share(&floors, &floors, &wishes, 395.0);
    near(
        &got,
        &[rules.keep_up_to, 395.0 - rules.keep_up_to - 80.0, 80.0],
    );
}

#[test]
fn the_others_give_up_width_toward_their_words_before_the_flexible_column_is_squeezed() {
    let rules = FitRules::standard();
    let floors = [50.0, 300.0, 50.0];
    let wishes = [450.0, 900.0, 80.0];
    let got = share(&floors, &floors, &wishes, 330.0);
    assert!((got[1] - rules.flex_least).abs() < 0.01, "{got:?}");
    assert!(
        got[0] > 50.0 && got[0] < 150.0 && got[2] > 50.0 && got[2] < 80.0,
        "{got:?}"
    );
    assert!((got.iter().sum::<f32>() - 330.0).abs() < 0.01);
}

#[test]
fn the_installer_offer_in_a_half_window_cuts_no_word() {
    let (heads, rows) = offer();
    let rows: Vec<&[String]> = rows.iter().map(Vec::as_slice).collect();
    let columns = Columns::of_dropping(heads.iter().copied(), &rows, 0.0, 370.0);
    let total: f32 = (0..4).map(|c| columns.width(c)).sum();
    assert!(total <= 370.5, "{total}");
    for row in &rows {
        for c in 0..4 {
            if columns.dropped(c) {
                continue;
            }
            let shown = columns.words(c, &row[c], false);
            for word in row[c].split_whitespace() {
                assert!(
                    shown.contains(word) || shown.contains('\u{2026}'),
                    "{word} in {shown}"
                );
            }
            assert!(
                !shown
                    .split_whitespace()
                    .any(|w| w.ends_with('\u{2026}') && w.len() < 3 && w != "\u{2026}"),
                "{shown}"
            );
        }
    }
    // the short description is the widest and is not cut to a few letters
    assert!(
        columns.width(1) >= FitRules::standard().flex_least,
        "{columns:?}"
    );
}

#[test]
fn the_last_column_goes_first_when_the_text_column_would_be_too_narrow() {
    let (heads, rows) = offer();
    let rows: Vec<&[String]> = rows.iter().map(Vec::as_slice).collect();
    let columns = Columns::of_dropping(heads.iter().copied(), &rows, 0.0, 330.0);
    assert!(!columns.dropped(0) && !columns.dropped(1));
    assert!(columns.dropped(3), "{columns:?}");
    // without the permission to drop, every column stays
    let kept = Columns::of(heads.iter().copied(), &rows, 0.0, 330.0);
    assert!((0..4).all(|c| !kept.dropped(c)));
}

#[test]
fn a_text_of_more_lines_than_allowed_ends_in_an_ellipsis_at_a_word_end() {
    let text = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho \
         sigma tau upsilon phi chi psi omega alpha beta gamma delta epsilon zeta eta theta iota kappa";
    let cells = [text.to_owned(), "x".to_owned()];
    let columns = Columns::of(["h", "h"].into_iter(), &[&cells], 0.0, 300.0);
    let shown = columns.words(0, text, false);
    assert!(shown.ends_with('\u{2026}'), "{shown}");
    let kept = shown.trim_end_matches('\u{2026}');
    assert!(text.starts_with(kept.trim_end()), "{shown}");
    assert!(
        text.contains(&format!("{} ", kept.rsplit(' ').next().unwrap_or("")))
            || text.ends_with(kept.rsplit(' ').next().unwrap_or("")),
        "{shown}"
    );
    // a text that fits is untouched
    assert_eq!(columns.words(0, "alpha beta", false), "alpha beta");
}

#[test]
fn the_measured_weights_are_those_the_style_sheets_draw() {
    // the head and the chosen row are drawn in these weights; the fit measures at the same numbers
    let table = crate::table::STYLES;
    let grid = crate::grid::STYLES;
    let chosen = |kind: &str| {
        format!(
            ".fs-{kind}-row-selected .fs-{kind}-cell-text {{ font-weight: {}; }}",
            crate::fit::WEIGHT
        )
    };
    let head = |kind: &str| {
        format!(
            ".fs-{kind}-headcell-text {{ color: var(--text-primary); font-size: var(--text-sm); font-weight: {}; }}",
            crate::fit::HEAD_WEIGHT
        )
    };
    assert!(
        table.contains(&chosen("table")),
        "the chosen row of the table is not drawn at the measured weight"
    );
    assert!(
        grid.contains(&chosen("grid")),
        "the chosen row of the grid is not drawn at the measured weight"
    );
    assert!(
        table.contains(&head("table")),
        "the head of the table is not drawn at the measured weight"
    );
    assert!(
        grid.contains(&head("grid")),
        "the head of the grid is not drawn at the measured weight"
    );
}

/// How many lines the toolkit itself makes of `text` at `room` pixels (its own wrap, at the size and weight the fit measures).
fn toolkit_lines(text: &str, room: f32) -> u32 {
    use blinc_layout::text_measure::{TextLayoutOptions, measure_text_with_options};
    let mut options = TextLayoutOptions::new();
    options.max_width = Some(room);
    options.font_weight = crate::fit::WEIGHT;
    let size = crate::list_view::text_size();
    measure_text_with_options(text, size, &options).line_count
}

#[test]
fn the_toolkits_own_wrap_of_the_text_after_wrapped_is_within_max_lines_at_the_same_width() {
    use crate::fit_priority::wrapped;
    // The theme is process-wide state that other tests install (once, for good): install it FIRST, so `wrapped()` and the toolkit
    // measure at the same size whatever the order of the tests (before, the toolkit side read the default size and failed when a
    // test with the host theme had run first).
    blinc_theme::ThemeState::init(
        fs_components_render::host_theme_bundle(),
        blinc_theme::ColorScheme::Light,
    );
    let text = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau upsilon phi chi psi omega";
    for room in [120.0_f32, 180.0, 240.0, 320.0, 480.0] {
        for max_lines in [1_usize, 2, 3, 5] {
            let shown = wrapped(text, room, max_lines);
            let lines = toolkit_lines(&shown, room);
            assert!(
                lines as usize <= max_lines,
                "room {room}, max {max_lines}: the toolkit makes {lines} lines of {shown:?}"
            );
            if shown != text {
                assert!(shown.ends_with('\u{2026}'), "{shown}");
            }
        }
    }
}
