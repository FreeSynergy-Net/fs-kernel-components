//! The view on the new shape (SN-8): every entry names its value kind and carries the ruling on a write in one scope.
//!
//! Pattern: Strategy ([`SettingsReader`]: who reads) + Value Object (the tree). The component of an entry comes from the
//! value-kind registry by [`SettingEntry::kind`]; what the ruling does to it is TOLD to the element, never asked by it.

use std::sync::Arc;

use fs_components_words::TextId;
use fs_kernel_decision::{Reasons, Ruling};
use fs_types::value_kind::ValueKindName;

use crate::access::Surface;
use crate::declare::{Catalog, Declaration};
use crate::names::{GroupId, Owner, SettingKey};
use crate::setting_why::SettingWhy;
use crate::write_ask::WriteScope;

/// Pattern: Value Object – the answer of the write rules about one entry ([`Surface::editable`]), kept to be told.
#[derive(Clone, Debug)]
pub struct EntryRuling(Arc<Ruling<(), Reasons<SettingWhy>>>);

impl EntryRuling {
    /// The answer as the rules gave it.
    #[must_use]
    pub fn new(ruling: Ruling<(), Reasons<SettingWhy>>) -> Self {
        todo!()
    }

    /// The four answers of the decision standard, every reason kept.
    #[must_use]
    pub fn ruling(&self) -> &Ruling<(), Reasons<SettingWhy>> {
        todo!()
    }
}

/// Pattern: Strategy – who reads a view: which declarations exist for them and the ruling on each.
pub trait SettingsReader<'a> {
    /// The declarations that exist for this reader, ordered by key.
    fn declared(&self) -> Vec<&'a Declaration>;

    /// The ruling on a write of `key`.
    fn ruling(&self, key: &SettingKey) -> EntryRuling;
}

/// Pattern: Adapter – a [`Surface`] reading in the scope given by the place the form was opened.
pub struct InScope<'v, 'a> {
    surface: &'v Surface<'a>,
    scope: &'v WriteScope,
}

impl<'v, 'a> InScope<'v, 'a> {
    /// `surface` reading in `scope`.
    #[must_use]
    pub fn new(surface: &'v Surface<'a>, scope: &'v WriteScope) -> Self {
        todo!()
    }
}

impl<'a> SettingsReader<'a> for InScope<'_, 'a> {
    fn declared(&self) -> Vec<&'a Declaration> {
        todo!()
    }

    fn ruling(&self, key: &SettingKey) -> EntryRuling {
        todo!()
    }
}

/// Pattern: Null Object – a catalog read without a view of the settings: nobody had a say (`Nothing`), never a yes.
pub struct Unasked<'a>(pub &'a Catalog);

impl<'a> SettingsReader<'a> for Unasked<'a> {
    fn declared(&self) -> Vec<&'a Declaration> {
        todo!()
    }

    fn ruling(&self, _key: &SettingKey) -> EntryRuling {
        todo!()
    }
}

/// Pattern: Value Object – one declared setting as a reader sees it.
#[derive(Clone, Debug)]
pub struct SettingEntry {
    declaration: Declaration,
    writable: EntryRuling,
}

impl SettingEntry {
    /// The declaration (default, place, text objects, limits of its kind).
    #[must_use]
    pub fn declaration(&self) -> &Declaration {
        todo!()
    }

    /// The key.
    #[must_use]
    pub fn key(&self) -> &SettingKey {
        todo!()
    }

    /// The name of its value kind: what the component registry (`ChooseComponent`) is asked with.
    #[must_use]
    pub fn kind(&self) -> &ValueKindName {
        todo!()
    }

    /// The ruling on a write in the scope of the view.
    #[must_use]
    pub fn writable(&self) -> &EntryRuling {
        todo!()
    }
}

/// Pattern: Value Object – one group with its entries.
#[derive(Clone, Debug)]
pub struct ScopedGroup {
    id: GroupId,
    entries: Vec<SettingEntry>,
}

impl ScopedGroup {
    /// The id as declared.
    #[must_use]
    pub fn id(&self) -> &GroupId {
        todo!()
    }

    /// The key of its name: `setting-group-` and the id.
    #[must_use]
    pub fn label_key(&self) -> TextId {
        todo!()
    }

    /// Its entries, ordered by key. Never empty.
    #[must_use]
    pub fn entries(&self) -> &[SettingEntry] {
        todo!()
    }
}

/// Pattern: Value Object – the answer to `app.settings` as one reader sees it.
#[derive(Clone, Debug, Default)]
pub struct ScopedView {
    groups: Vec<ScopedGroup>,
}

impl ScopedView {
    /// The groups of `reader`, of one `owner` or of all, narrowed by `key` (a declared setting or a group id; anything
    /// else gives an empty list).
    #[must_use]
    pub fn of<'a>(
        reader: &dyn SettingsReader<'a>,
        owner: Option<&Owner>,
        key: Option<&str>,
    ) -> Self {
        todo!()
    }

    /// The groups, ordered by id. May be empty.
    #[must_use]
    pub fn groups(&self) -> &[ScopedGroup] {
        todo!()
    }
}
