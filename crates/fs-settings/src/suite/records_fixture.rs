//! What the rules of the suite `profile-records` need: a fresh implementation of the port.
//!
//! Pattern: Strategy (supplied by the provider under test: [`super::RecordsBench`] for [`crate::MemoryRecords`], the database
//! adapter of the module `fs-setting`).

use std::sync::Arc;

use crate::profiles::ProfileRecords;

/// A provider of record keepers for the rules of [`super::ProfileRecordsSuite`].
pub trait ProfileRecordsFixture {
    /// A fresh, empty keeper (each rule starts here).
    fn fresh(&mut self) -> Arc<dyn ProfileRecords>;
}
