//! The store around the keeper under test for rules 8 to 10: the subject `run` ships one profile, `sealed`; the person may
//! lock, so a refusal never comes from a missing right.
//!
//! Pattern: Object Mother (the store, the person and the profiles of the rules).

// `Refusal` is the one refusal type of the contract
#![allow(clippy::result_large_err)]

use std::sync::Arc;

use fs_conformance::Coded;
use fs_interfaces::module::{Actor, Caller, Context, Refusal, Value};
use fs_interfaces::object::{Node, ProfileSubject, Registry};
use fs_types::{BasicValue, PersonArt, PersonRef, Reference};

use super::codes::SuiteCode;
use super::records_check::fail;
use crate::profiles::{
    KIND, LockProfiles, ProfileRecords, ProfileStore, RunSubject, ShippedProfiles,
};

pub(crate) const RUN: &str = RunSubject::KEY;

struct Sealed;

impl ShippedProfiles for Sealed {
    fn read(&self) -> Result<Vec<Node>, Refusal> {
        Ok(vec![sealed()])
    }
}

struct MayLock;

impl LockProfiles for MayLock {
    fn may_lock(&self, _who: &Context) -> bool {
        true
    }
}

/// A valid profile of the subject `run`.
pub(crate) fn profile(name: &str) -> Node {
    let mut node = Node::new(KIND, name);
    node.values = vec![
        Value::new("command", "task.claim"),
        Value::new("budget.steps", "3"),
    ];
    node
}

/// The shipped profile.
pub(crate) fn sealed() -> Node {
    let mut node = profile("sealed");
    node.values[0] = Value::new("command", "capture.read");
    node
}

/// A store over `records`. A subject that cannot be registered leaves the registry empty, and the rules fail.
pub(crate) fn store(records: Arc<dyn ProfileRecords>) -> ProfileStore {
    let mut subjects: Registry<dyn ProfileSubject> = Registry::default();
    let _first_of_an_empty_registry =
        subjects.register(Box::new(RunSubject::new(Arc::new(Sealed))));
    ProfileStore::new(subjects, records).with_locks(Arc::new(MayLock))
}

/// A person at a connection.
pub(crate) fn person() -> Result<Context, Coded<SuiteCode>> {
    let id = Reference::parse("https://example.org/ada")
        .map_err(|_| fail(SuiteCode::StandardMissing, 0))?;
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let person = PersonRef {
        id,
        art: PersonArt::Person,
        abzug: None,
    };
    Ok(Context::from_connection(caller, Actor::Person, person))
}
