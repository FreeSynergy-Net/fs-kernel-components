//! Where a place lies on the screen.
//!
//! Pattern: Facade over the projection and the view – the host draws with these pixels and never knows the projection; the
//! canvas works it out once, in the same way as it turns a pointer pixel into a world place.

use std::sync::Arc;

use fs_components_form::capability::Viewport;
use fs_components_form::view2d::{Pixel, Point};

use super::Canvas;
use crate::lock::lock;

impl Canvas {
    /// The pixel of the screen where the world place `at` lies, through the projection and the view as they are now.
    #[must_use]
    pub fn to_screen(&self, at: Point) -> Pixel {
        let projection = Arc::clone(&lock(&self.projection));
        projection.to_screen(&self.view(), at)
    }
}
