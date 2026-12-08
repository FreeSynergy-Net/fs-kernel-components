//! Where a thing is: a value, not a component.
//!
//! Pattern: Value Object – wraps `scene.place` and `scene.body`, parsed once.

use fs_components_form::component::BodyWord;
use fs_types::TypeProblem;
use fs_types::value_kind::Written;

/// Pattern: Value Object – translation, rotation, scale (ten numbers, glTF) and the body word.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
    place: [f32; 10],
    body: BodyWord,
}

impl Placement {
    /// Read the two scene fields.
    ///
    /// # Errors
    /// Not ten numbers, or not a body word.
    pub fn parse(place: &Written, body: &Written) -> Result<Self, TypeProblem> {
        todo!("CV-3c body, after the trait review: {place:?} {body:?}")
    }

    /// The numbers, for the stage (the outer edge).
    #[must_use]
    pub fn trs(&self) -> &[f32; 10] {
        &self.place
    }

    /// The body word, for the stage (the outer edge).
    #[must_use]
    pub fn body(&self) -> &BodyWord {
        &self.body
    }
}
