//! Tests of loading a `Catalog` from a table.
//!
//! Pattern: none (tests). Against the public API only.

use fs_components_words::{Args, Catalog, EnglishPlural, Words};

#[test]
fn catalog_from_text_table() {
    let text = "# comment\n\nfiles.one = One file\ngreet = Hallo {name}, a=b\n";
    let c = Catalog::from_text(EnglishPlural, text).unwrap();
    assert_eq!(c.say(&"files.one".into(), &Args::new()).text(), "One file");
    assert_eq!(
        c.say(&"greet".into(), &Args::new().text("name", "X"))
            .text(),
        "Hallo X, a=b"
    );
}

#[test]
fn catalog_from_text_reports_the_bad_line() {
    let e = Catalog::from_text(EnglishPlural, "ok = fine\nno equals sign\n").unwrap_err();
    assert_eq!(e.line(), 2);
    let e = Catalog::from_text(EnglishPlural, "ok = fine\nbad = {x\n").unwrap_err();
    assert_eq!(e.line(), 2);
    assert!(e.to_string().contains("line 2"));
}

#[test]
fn later_entry_replaces_earlier() {
    let c = Catalog::from_table(EnglishPlural, &[("a", "one"), ("a", "two")]);
    assert_eq!(c.say(&"a".into(), &Args::new()).text(), "two");
}

#[test]
fn dates_and_numbers_keep_their_kind_and_render_neutrally() {
    let c = Catalog::from_table(EnglishPlural, &[("t", "{d} {t} {n}")]);
    let args = Args::new()
        .date("d", 1_000_000_000)
        .time("t", 1_000_000_000)
        .number("n", 2.5);
    assert_eq!(c.say(&"t".into(), &args).text(), "2001-09-09 01:46 2.5");
    let args = Args::new()
        .date("d", -86_400)
        .time("t", -1)
        .number("n", 3.0);
    assert_eq!(c.say(&"t".into(), &args).text(), "1969-12-31 23:59 3");
}
