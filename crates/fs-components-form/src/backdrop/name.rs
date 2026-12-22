//! The names of a backdrop kind and of a picture.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) – parsed once at the edge, never a bare string.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

use crate::component::word_name;

word_name!(
    /// A backdrop kind by name (`none`, `grid`, `picture`): the catalog word.
    BackdropName
);
word_name!(
    /// A picture by its catalog name; the host gets the picture from its picture source (never a file path here).
    PictureName
);
