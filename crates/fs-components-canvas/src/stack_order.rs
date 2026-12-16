//! The draw order of a canvas.
//!
//! Pattern: Value Object – the bands of a canvas, back to front, read from data (`data/stacking.toml`); drawing and finding
//! under the pointer both ask this one order, so what is drawn on top is found first.

use fs_components_form::view2d::ViewProblem;
use fs_components_form::view2d::table::{bad, parse};

/// Pattern: Value Object – one band of the order: a set of things drawn together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Band {
    /// The grid or what lies behind everything.
    Backdrop,
    /// The notes (free texts).
    Notes,
    /// The connectors.
    Edges,
    /// The cards and frames that are not selected.
    Items,
    /// The selected or dragged items, with their handles.
    Chosen,
    /// The rubber band, the shadows and what the tool shows.
    Overlay,
}

impl Band {
    /// The band of a data word.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "backdrop" => Self::Backdrop,
            "notes" => Self::Notes,
            "edges" => Self::Edges,
            "items" => Self::Items,
            "chosen" => Self::Chosen,
            "overlay" => Self::Overlay,
            _ => return None,
        })
    }

    /// Every band, once (what the data must name).
    const ALL: [Self; 6] = [
        Self::Backdrop,
        Self::Notes,
        Self::Edges,
        Self::Items,
        Self::Chosen,
        Self::Overlay,
    ];
}

/// Pattern: Value Object – all bands, back to front.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StackOrder {
    bands: Vec<Band>,
}

impl StackOrder {
    /// The default, from `data/stacking.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../data/stacking.toml")).expect("data/stacking.toml is valid")
    }

    /// From the text of a data file.
    ///
    /// # Errors
    /// `BadData` when the order is missing, names a word that is no band, or does not name every band exactly once.
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let table = parse(text)?;
        let words = table
            .get("stack")
            .and_then(|s| s.get("order"))
            .and_then(toml::Value::as_array)
            .ok_or_else(|| bad("stack.order is missing or not a list"))?;
        let mut bands = Vec::new();
        for word in words {
            let word = word
                .as_str()
                .ok_or_else(|| bad("stack.order holds a non-word"))?;
            let band = Band::parse(word).ok_or_else(|| bad(&format!("unknown band {word}")))?;
            if bands.contains(&band) {
                return Err(bad(&format!("band {word} stands twice")));
            }
            bands.push(band);
        }
        if Band::ALL.iter().any(|band| !bands.contains(band)) {
            return Err(bad("stack.order must name every band"));
        }
        Ok(Self { bands })
    }

    /// The bands, back to front.
    #[must_use]
    pub fn bands(&self) -> &[Band] {
        &self.bands
    }

    /// How far to the front `band` lies (0 = the back).
    #[must_use]
    pub fn rank(&self, band: Band) -> usize {
        self.bands.iter().position(|b| *b == band).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::{Band, StackOrder};

    #[test]
    fn the_shipped_order_is_the_agreed_one() {
        let order = StackOrder::standard();
        assert_eq!(
            order.bands(),
            [
                Band::Backdrop,
                Band::Notes,
                Band::Edges,
                Band::Items,
                Band::Chosen,
                Band::Overlay
            ]
        );
    }

    #[test]
    fn the_order_is_data() {
        let order = StackOrder::parse(
            r#"[stack]
order = ["backdrop", "edges", "notes", "items", "chosen", "overlay"]"#,
        )
        .expect("valid");
        assert!(order.rank(Band::Edges) < order.rank(Band::Notes));
    }

    #[test]
    fn a_missing_a_doubled_or_an_unknown_band_is_refused() {
        for bad in [
            r#"[stack]
order = ["backdrop"]"#,
            r#"[stack]
order = ["backdrop","backdrop","notes","edges","items","chosen","overlay"]"#,
            r#"[stack]
order = ["backdrop","notes","edges","items","chosen","overlay","sky"]"#,
        ] {
            assert!(StackOrder::parse(bad).is_err(), "{bad}");
        }
    }
}
