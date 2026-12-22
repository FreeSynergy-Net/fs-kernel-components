//! The name of a projection kind.
//!
//! Pattern: Value Object under a Layer Supertype (`CheckedName`) – parsed once at the edge, never a bare string.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

use crate::component::word_name;

word_name!(
    /// A projection by name (`plane`; later `web-mercator`): the catalog word of the kind.
    ProjectionName
);
