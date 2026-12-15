//! Where an item is and how big.
//!
//! Pattern: Value Object – a position, a size and a layer, immutable. The exact decimals of the module are turned into a
//! `Point` once at the edge (the binding); the Placement RULES stay in the board module, not here.

use fs_components_form::view2d::{Bounds, Coord, Offset, Point, Span};

/// Pattern: Value Object – the stacking layer of an item (higher = in front). The module decides it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Layer(i32);

impl Layer {
    /// A layer.
    #[must_use]
    pub const fn new(layer: i32) -> Self {
        Self(layer)
    }

    /// The number, for the wire.
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

/// Pattern: Value Object – the place of one item: top-left corner, size, layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    origin: Point,
    width: Span,
    height: Span,
    layer: Layer,
}

impl Placement {
    /// A placement.
    #[must_use]
    pub fn new(origin: Point, width: Span, height: Span, layer: Layer) -> Self {
        Self {
            origin,
            width,
            height,
            layer,
        }
    }

    /// The top-left corner.
    #[must_use]
    pub fn origin(&self) -> Point {
        self.origin
    }

    /// Across.
    #[must_use]
    pub fn width(&self) -> Span {
        self.width
    }

    /// Down.
    #[must_use]
    pub fn height(&self) -> Span {
        self.height
    }

    /// In front of or behind the others.
    #[must_use]
    pub fn layer(&self) -> Layer {
        self.layer
    }

    /// The box the item covers.
    #[must_use]
    pub fn bounds(&self) -> Bounds {
        Bounds::between(self.origin, self.far_corner())
    }

    /// The corner opposite the origin (where the resize handle sits).
    #[must_use]
    pub fn far_corner(&self) -> Point {
        Point::of(
            Coord::saturating(self.origin.x().get() + self.width.get()),
            Coord::saturating(self.origin.y().get() + self.height.get()),
        )
    }

    /// The middle (where a connector meets the item).
    #[must_use]
    pub fn middle(&self) -> Point {
        self.bounds().centre()
    }

    /// The same item moved by `by`.
    #[must_use]
    pub fn moved(&self, by: Offset) -> Self {
        Self {
            origin: self.origin.moved(by),
            ..*self
        }
    }

    /// The same item with the far corner moved by `by`; `None` when it would have no size left.
    #[must_use]
    pub fn resized(&self, by: Offset) -> Option<Self> {
        let width = Span::new(self.width.get() + by.dx().get()).ok()?;
        let height = Span::new(self.height.get() + by.dy().get()).ok()?;
        Some(Self {
            width,
            height,
            ..*self
        })
    }

    /// The same item on another layer.
    #[must_use]
    pub fn on_layer(&self, layer: Layer) -> Self {
        Self { layer, ..*self }
    }
}
