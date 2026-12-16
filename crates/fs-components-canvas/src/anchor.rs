//! Where a connector end sits on its item.
//!
//! Pattern: Value Object – an end is `Auto` (the engine picks the border point toward the other end) or `Fixed` at one of the
//! eight points of the item; the eight are a closed set, named in ONE place (`AnchorPoint`), their words come from data.

use fs_components_form::view2d::table::{bad, number, parse};
use fs_components_form::view2d::{Bounds, Coord, Point, Span, ViewProblem};

/// Pattern: Value Object – one of the eight fixed points of an item: four corners and four middles of the sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnchorPoint {
    /// The top-left corner.
    TopLeft,
    /// The middle of the top side.
    Top,
    /// The top-right corner.
    TopRight,
    /// The middle of the right side.
    Right,
    /// The bottom-right corner.
    BottomRight,
    /// The middle of the bottom side.
    Bottom,
    /// The bottom-left corner.
    BottomLeft,
    /// The middle of the left side.
    Left,
}

impl AnchorPoint {
    /// All eight, clockwise from the top-left (the order of the words in `data/anchors.toml`).
    pub const ALL: [Self; 8] = [
        Self::TopLeft,
        Self::Top,
        Self::TopRight,
        Self::Right,
        Self::BottomRight,
        Self::Bottom,
        Self::BottomLeft,
        Self::Left,
    ];

    /// Where this point lies on `bounds`.
    #[must_use]
    pub fn at(self, bounds: &Bounds) -> Point {
        let (min, max, mid) = (bounds.min(), bounds.max(), bounds.centre());
        let (left, centre, right) = (min.x(), mid.x(), max.x());
        let (top, middle, bottom) = (min.y(), mid.y(), max.y());
        let (x, y) = match self {
            Self::TopLeft => (left, top),
            Self::Top => (centre, top),
            Self::TopRight => (right, top),
            Self::Right => (right, middle),
            Self::BottomRight => (right, bottom),
            Self::Bottom => (centre, bottom),
            Self::BottomLeft => (left, bottom),
            Self::Left => (left, middle),
        };
        Point::of(x, y)
    }
}

/// Pattern: Value Object – one end of a connector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Anchor {
    /// The engine picks the border point toward the other end.
    #[default]
    Auto,
    /// Stays at this point when the items move or resize.
    Fixed(AnchorPoint),
}

/// Pattern: Value Object – the two ends of a connector.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Ends {
    /// The end at the `from` item.
    pub from: Anchor,
    /// The end at the `to` item.
    pub to: Anchor,
}

/// Pattern: Value Object (from data) – the words of the anchors and how near a drop must be to a point.
#[derive(Clone, Debug, PartialEq)]
pub struct AnchorRules {
    auto: String,
    points: Vec<String>,
    reach: Span,
}

impl AnchorRules {
    /// The default, from `data/anchors.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        Self::parse(include_str!("../data/anchors.toml")).expect("data/anchors.toml is valid")
    }

    /// The default, parsed once.
    #[must_use]
    pub fn shared() -> &'static Self {
        static SHARED: std::sync::OnceLock<AnchorRules> = std::sync::OnceLock::new();
        SHARED.get_or_init(Self::standard)
    }

    /// From the text of a data file.
    ///
    /// # Errors
    /// `BadData` when a word is missing, the eight words are not eight different ones, or the reach is not above zero.
    pub fn parse(text: &str) -> Result<Self, ViewProblem> {
        let table = parse(text)?;
        let words = table.get("words");
        let auto = words
            .and_then(|w| w.get("auto"))
            .and_then(toml::Value::as_str)
            .ok_or_else(|| bad("words.auto is missing"))?
            .to_owned();
        let points: Vec<String> = words
            .and_then(|w| w.get("points"))
            .and_then(toml::Value::as_array)
            .ok_or_else(|| bad("words.points is missing"))?
            .iter()
            .filter_map(|w| w.as_str().map(str::to_owned))
            .collect();
        let distinct = points
            .iter()
            .enumerate()
            .all(|(i, w)| *w != auto && !points[..i].contains(w));
        if points.len() != AnchorPoint::ALL.len() || !distinct {
            return Err(bad(
                "words.points must be eight different words, none the auto word",
            ));
        }
        Ok(Self {
            auto,
            points,
            reach: Span::new(number(&table, "zone", "reach_pixels")?)?,
        })
    }

    /// The anchor of a saved word; no word or the auto word is `Auto`, a word that is none of the nine is `None`.
    #[must_use]
    pub fn parse_anchor(&self, word: Option<&str>) -> Option<Anchor> {
        match word.map(str::trim) {
            None | Some("") => Some(Anchor::Auto),
            Some(w) if w == self.auto => Some(Anchor::Auto),
            Some(w) => self
                .points
                .iter()
                .position(|p| p == w)
                .map(|i| Anchor::Fixed(AnchorPoint::ALL[i])),
        }
    }

    /// The word to save: `None` for `Auto` (absent = auto).
    #[must_use]
    pub fn word_of(&self, anchor: Anchor) -> Option<&str> {
        match anchor {
            Anchor::Auto => None,
            Anchor::Fixed(point) => AnchorPoint::ALL
                .iter()
                .position(|p| *p == point)
                .map(|i| self.points[i].as_str()),
        }
    }

    /// How near (pixels) a drop must be to a point.
    #[must_use]
    pub fn reach(&self) -> Span {
        self.reach
    }

    /// The anchor a drop at `at` means on an item of `bounds`: the nearest of the eight points when `at` is within `reach`
    /// (world units), else `Auto` (the middle of the item).
    #[must_use]
    pub fn drop_on(&self, bounds: &Bounds, at: Point, reach: Span) -> Anchor {
        AnchorPoint::ALL
            .iter()
            .map(|point| {
                let p = point.at(bounds);
                (
                    *point,
                    (p.x().get() - at.x().get()).hypot(p.y().get() - at.y().get()),
                )
            })
            .filter(|(_, d)| *d <= reach.get())
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(Anchor::Auto, |(point, _)| Anchor::Fixed(point))
    }

    /// The points of `bounds` the handles show (all eight).
    #[must_use]
    pub fn handles(&self, bounds: &Bounds) -> Vec<Point> {
        AnchorPoint::ALL.iter().map(|p| p.at(bounds)).collect()
    }
}

/// A point from two numbers that are known finite.
pub(crate) fn world(x: f64, y: f64) -> Point {
    Point::of(Coord::saturating(x), Coord::saturating(y))
}

#[cfg(test)]
mod tests {
    use fs_components_form::view2d::{Bounds, Point, Span};

    use super::{Anchor, AnchorPoint, AnchorRules};

    fn bounds() -> Bounds {
        Bounds::between(
            Point::new(0.0, 0.0).unwrap(),
            Point::new(100.0, 60.0).unwrap(),
        )
    }

    #[test]
    fn the_eight_points_lie_on_the_border() {
        let b = bounds();
        let p = |a: AnchorPoint| a.at(&b);
        assert_eq!(
            (
                p(AnchorPoint::TopLeft).x().get(),
                p(AnchorPoint::TopLeft).y().get()
            ),
            (0.0, 0.0)
        );
        assert_eq!(p(AnchorPoint::Top).x().get(), 50.0);
        assert_eq!(p(AnchorPoint::Right).y().get(), 30.0);
        assert_eq!(p(AnchorPoint::BottomRight).x().get(), 100.0);
        assert_eq!(p(AnchorPoint::BottomRight).y().get(), 60.0);
    }

    #[test]
    fn words_round_trip_and_absent_is_auto() {
        let rules = AnchorRules::standard();
        for point in AnchorPoint::ALL {
            let word = rules.word_of(Anchor::Fixed(point)).expect("a word");
            assert_eq!(rules.parse_anchor(Some(word)), Some(Anchor::Fixed(point)));
        }
        assert_eq!(rules.parse_anchor(None), Some(Anchor::Auto));
        assert_eq!(rules.parse_anchor(Some("")), Some(Anchor::Auto));
        assert_eq!(rules.word_of(Anchor::Auto), None);
        assert_eq!(rules.parse_anchor(Some("sideways")), None);
    }

    #[test]
    fn a_drop_in_the_middle_is_auto_and_near_a_corner_is_fixed() {
        let rules = AnchorRules::standard();
        let reach = Span::new(12.0).unwrap();
        let at = |x, y| Point::new(x, y).unwrap();
        assert_eq!(
            rules.drop_on(&bounds(), at(50.0, 30.0), reach),
            Anchor::Auto
        );
        assert_eq!(
            rules.drop_on(&bounds(), at(3.0, 4.0), reach),
            Anchor::Fixed(AnchorPoint::TopLeft)
        );
        assert_eq!(
            rules.drop_on(&bounds(), at(52.0, 58.0), reach),
            Anchor::Fixed(AnchorPoint::Bottom)
        );
    }
}
