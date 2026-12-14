//! The decimal separator of the language at the text edge: the number input, the measure input, display and cell, and the editable
//! table cell. The value is always the exact decimal; only the typed and shown text changes (`1,5` in German, `1.5` in English).
//!
//! Tests: model tests over `FieldInput::decimal`, `FieldInput::problem`, `MeasureInput::measure`, `measure_text`.
#![allow(clippy::pedantic)]

use std::sync::Arc;

use fs_components_fields::{
    FieldInput, KeysAsText, Look, MeasureInput, NumberFormat, Problem, Say, UnitList, measure_text,
};
use fs_components_styles::StyleId;
use fs_types::{Decimal, Measure, UnitRef};

/// A `Say` of a language: the keys come back as text, the number format is the language's.
struct Lang(NumberFormat);

impl Say for Lang {
    fn say(&self, key: &str) -> String {
        key.to_owned()
    }
    fn number_format(&self) -> NumberFormat {
        self.0
    }
}

fn de() -> Arc<dyn Say> {
    Arc::new(Lang(NumberFormat::new(',', Some('.'))))
}
fn en() -> Arc<dyn Say> {
    Arc::new(KeysAsText)
}
fn look() -> Look {
    Look::new(StyleId::Admin, false)
}
fn eur() -> UnitRef {
    UnitRef::currency("EUR").unwrap()
}
fn dec(s: &str) -> Decimal {
    Decimal::parse(s).unwrap()
}
fn measure_input(say: Arc<dyn Say>) -> MeasureInput {
    MeasureInput::new(look(), say, Arc::new(UnitList::new(vec![eur()])))
}

#[test]
fn the_number_input_reads_and_shows_the_separator_of_the_language() {
    let typed_de = FieldInput::number(look(), de()).typed(vec!["1,5".to_owned()]);
    assert_eq!(typed_de.decimal(), Ok(Some(dec("1.5"))));
    assert_eq!(typed_de.problem(), None);
    let typed_en = FieldInput::number(look(), en()).typed(vec!["1.5".to_owned()]);
    assert_eq!(typed_en.decimal(), Ok(Some(dec("1.5"))));
    // a stored (canonical) value is shown in the language's separator (the arrows write it back the same way)
    let shown = FieldInput::number(look(), de()).value("1.5");
    assert_eq!(shown.parts(), ["1,5"]);
    assert_eq!(
        FieldInput::number(look(), en()).value("1.5").parts(),
        ["1.5"]
    );
}

#[test]
fn the_other_separator_is_refused_as_ambiguous() {
    let wrong_de = FieldInput::number(look(), de()).typed(vec!["1.5".to_owned()]);
    assert_eq!(wrong_de.problem(), Some(Problem::AmbiguousNumber));
    assert_eq!(wrong_de.decimal(), Err(Problem::AmbiguousNumber));
    let wrong_en = FieldInput::number(look(), en()).typed(vec!["1,5".to_owned()]);
    assert_eq!(wrong_en.problem(), Some(Problem::AmbiguousNumber));
    let text = FieldInput::number(look(), de()).typed(vec!["abc".to_owned()]);
    assert_eq!(text.problem(), Some(Problem::NotANumber));
}

#[test]
fn the_measure_round_trips_in_both_profiles_with_the_same_decimal() {
    let price = Measure::new(dec("12.50"), eur());
    for (say, shown) in [(de(), "12,50 EUR"), (en(), "12.50 EUR")] {
        assert_eq!(measure_text(&price, say.as_ref()), shown);
        let input = measure_input(Arc::clone(&say)).value(&price);
        assert_eq!(input.measure(), Ok(Some(price.clone())));
    }
    let typed = measure_input(de()).typed("1,5", &eur());
    assert_eq!(typed.measure(), Ok(Some(Measure::new(dec("1.5"), eur()))));
    let wrong = measure_input(de()).typed("1.5", &eur());
    assert_eq!(wrong.measure(), Err(Problem::AmbiguousNumber));
    let same = measure_input(en()).typed("1.5", &eur());
    assert_eq!(same.measure(), typed.measure());
}
