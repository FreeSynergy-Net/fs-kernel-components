//! THROW-AWAY: what does a fresh FontRegistry answer BEFORE vs AFTER the lazy system scan, per weight?
#![allow(clippy::pedantic)]
use blinc_text::{FontRegistry, GenericFont};
fn show(r: &mut FontRegistry, tag: &str) {
    for (g, name) in [(GenericFont::System, "System"), (GenericFont::SansSerif, "Sans")] {
        for w in [400u16, 600] {
            let f = r.resolve_styled(None, g, w, false);
            eprintln!("{tag} {name} w{w}: {:?}", f.map(|f| (f.id(), f.family_name().to_owned(), f.weight(), f.variation_weight(), f.has_weight_axis())));
        }
    }
    for w in [400u16, 600] {
        let f = r.resolve_styled(Some("Inter, Noto Sans, DejaVu Sans"), GenericFont::System, w, false);
        eprintln!("{tag} stack w{w}: {:?}", f.map(|f| (f.id(), f.family_name().to_owned(), f.weight(), f.variation_weight(), f.has_weight_axis())));
    }
}
#[test]
fn order_a_400_first() { let mut r = FontRegistry::new(); show(&mut r, "A-before-scan"); let _ = r.resolve_styled(Some("NoSuchFontZZ"), GenericFont::System, 400, false); eprintln!("-- forced scan (miss) --"); show(&mut r, "A-after-scan(cached)"); let mut r2 = FontRegistry::new(); let _ = r2.resolve_styled(Some("NoSuchFontZZ"), GenericFont::System, 400, false); show(&mut r2, "B-fresh-scan-first"); }
