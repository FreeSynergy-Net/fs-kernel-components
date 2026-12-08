//! The block `when-input` on the component base (CV-3): a [`Primitive`] that draws ONE value of time and edits it through
//! the shared [`Draft`].
//!
//! Pattern: Adapter – the face made by the old path ([`crate::WhenInput::of`], kept as it is) stands behind the family
//! traits `ValueOnFlat` + `Edits`; the value kind's name finds its object in the same registry ([`crate::kinds`]), so no
//! `match` over the kinds is added. What is typed goes into the [`Draft`] (the one draft logic, `ValueKind::check` for the
//! problem); the states are kept by [`States`] and told from outside, never decided here.

use std::marker::PhantomData;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use blinc_layout::div::Div;
use fs_components_core::flat::{
    FlatComponent, FlatCtx, MountedFlat, MountedFlatValue, Primitive, ValueOnFlat,
};
use fs_components_form::capability::{Capabilities, Done, Draft, DraftAt, Edits, Told};
use fs_components_form::component::{
    CommandSlot, Component, ComponentName, ComponentRole, Content, Family, Mounted, MountedValue,
    Room, Serves, ShownValue,
};
use fs_components_form::state::{HasState, States};
use fs_types::TypeProblem;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{
    BasicKind, Canonical, Part, StandardName, ValueKind, ValueKindName, Written,
};

use crate::input::{WhenFace, WhenSetup};
use crate::kinds;
use crate::month::SmallMonth;

/// The block name in the catalog (the contract's word).
const BLOCK: &str = "when-input";
/// The role it serves (ADR 0066 §4).
const ROLE: &str = "input";

/// Pattern: Factory (catalog entry) – the `when-input` component for every value kind of time, with the small month `M`.
pub struct WhenComponent<M: SmallMonth> {
    name: ComponentName,
    serves: Vec<Serves>,
    setup: WhenSetup,
    month: PhantomData<fn() -> M>,
}

impl<M: SmallMonth + 'static> WhenComponent<M> {
    /// The component; each mounted input starts from `setup` (ids, look, words, today) with the shown value put in.
    ///
    /// # Errors
    /// A [`TypeProblem`] if the block or role word breaks the word rule (it cannot: they are contract words).
    pub fn new(setup: WhenSetup) -> Result<Self, TypeProblem> {
        let role = ComponentRole::parse(ROLE)?;
        let serves = kinds::registry::<M>()
            .iter()
            .filter_map(kinds::WhenKind::name)
            .map(|kind| Serves {
                kind,
                role: role.clone(),
            })
            .collect();
        Ok(Self {
            name: ComponentName::parse(BLOCK)?,
            serves,
            setup,
            month: PhantomData,
        })
    }
}

impl<M: SmallMonth + 'static> Component for WhenComponent<M> {
    fn name(&self) -> &ComponentName {
        &self.name
    }

    fn families(&self) -> &[Family] {
        &[Family::Flat]
    }

    fn serves(&self) -> &[Serves] {
        &self.serves
    }

    fn commands(&self) -> &[CommandSlot] {
        &[]
    }
}

impl<M: SmallMonth + 'static> FlatComponent for WhenComponent<M> {}

impl<M: SmallMonth + 'static> ValueOnFlat for WhenComponent<M> {
    fn mount_value(&self, value: ShownValue, ctx: FlatCtx) -> Box<dyn MountedFlatValue> {
        Box::new(MountedWhen::<M>::mount(self.setup.clone(), &value, &ctx))
    }
}

impl<M: SmallMonth + 'static> Primitive for WhenComponent<M> {}

/// Pattern: Adapter – a leaf value kind of fs-types (`BasicKind::of` lends it for the whole run) as the shared
/// `Arc<dyn ValueKind>` the [`Draft`] holds.
#[derive(Debug)]
struct LeafKind(&'static BasicKind);

impl ValueKind for LeafKind {
    fn name(&self) -> &ValueKindName {
        self.0.name()
    }

    fn standard(&self) -> &StandardName {
        self.0.standard()
    }

    fn parts(&self) -> &[Part] {
        self.0.parts()
    }

    fn check(&self, written: &Written) -> Result<Canonical, TypeProblem> {
        self.0.check(written)
    }
}

/// Pattern: Null Object – a kind this input does not serve: no text is a value of it.
#[derive(Debug)]
struct NotOfTime(ValueKindName);

impl ValueKind for NotOfTime {
    fn name(&self) -> &ValueKindName {
        &self.0
    }

    fn standard(&self) -> &StandardName {
        static NONE: OnceLock<StandardName> = OnceLock::new();
        NONE.get_or_init(|| StandardName::parse("none").expect("a constant name"))
    }

    fn parts(&self) -> &[Part] {
        &[]
    }

    fn check(&self, _written: &Written) -> Result<Canonical, TypeProblem> {
        Err(TypeProblem::NotALeaf)
    }
}

/// Pattern: Composite (instance) – one mounted time input: its face, its draft, its states.
struct MountedWhen<M: SmallMonth> {
    setup: WhenSetup,
    shown: Mutex<Option<Arc<dyn WhenFace>>>,
    draft: Arc<Draft>,
    states: States,
    month: PhantomData<fn() -> M>,
}

impl<M: SmallMonth + 'static> MountedWhen<M> {
    /// Mount over `value`: the face of its kind, with every change typed into the draft.
    fn mount(setup: WhenSetup, value: &ShownValue, ctx: &FlatCtx) -> Self {
        // The catalog chooses this component only for the leaf kinds of time it serves; any other kind is refused, never
        // checked as something else.
        let served = kinds::registry::<M>()
            .iter()
            .filter_map(kinds::WhenKind::name)
            .any(|kind| kind == value.kind);
        let leaf = value
            .kind
            .as_basic()
            .filter(|_| served)
            .and_then(BasicKind::of);
        let kind: Arc<dyn ValueKind> = match leaf {
            Some(leaf) => Arc::new(LeafKind(leaf)),
            None => Arc::new(NotOfTime(value.kind.clone())),
        };
        let mounted = Self {
            setup,
            shown: Mutex::new(None),
            draft: Arc::new(Draft::new(kind, Arc::clone(&ctx.draw.write))),
            states: States::new(),
            month: PhantomData,
        };
        mounted.show(value);
        mounted
    }

    /// Make the face for `value` (the old path), typing every change into the draft before the host is told.
    fn show(&self, value: &ShownValue) {
        let latest: Arc<OnceLock<Arc<dyn WhenFace>>> = Arc::new(OnceLock::new());
        let (draft, read, host) = (
            Arc::clone(&self.draft),
            Arc::clone(&latest),
            Arc::clone(&self.setup.changed),
        );
        let setup = self
            .setup
            .clone()
            .value(&text_of(value))
            .on_change(move || {
                if let Some(face) = read.get() {
                    let _told = draft.type_in(&DraftAt::default(), &Written::new(&face.text()));
                }
                host();
            });
        let face = crate::WhenInput::of::<M>(&value.kind, &setup);
        if let Some(face) = &face {
            let _set = latest.set(Arc::clone(face));
        }
        *self.shown.lock().unwrap_or_else(PoisonError::into_inner) = face;
    }
}

/// The stored text of a leaf value; nothing for a missing one (a withheld value is told to the states, not drawn).
fn text_of(value: &ShownValue) -> String {
    match &value.content {
        Content::Leaf(canonical) => canonical.as_str().to_owned(),
        _ => String::new(),
    }
}

impl<M: SmallMonth + 'static> Mounted for MountedWhen<M> {
    fn capabilities(&self) -> Capabilities<'_> {
        Capabilities {
            edits: Some(self),
            ..Capabilities::NONE
        }
    }
}

impl<M: SmallMonth + 'static> HasState for MountedWhen<M> {
    fn states(&self) -> &States {
        &self.states
    }
}

impl<M: SmallMonth + 'static> Edits for MountedWhen<M> {
    fn draft(&self) -> &Draft {
        &self.draft
    }
}

impl<M: SmallMonth + 'static> MountedFlat for MountedWhen<M> {
    fn build(&self, _room: Room) -> Div {
        self.shown
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map_or_else(blinc_layout::div::div, |face| face.build())
    }
}

impl<M: SmallMonth + 'static> MountedValue for MountedWhen<M> {
    /// The value read again: the draft is dropped and a new face is made over the stored value.
    fn refresh(&self, value: ShownValue) -> Told {
        let _dropped = self.draft.discard(&DraftAt::default());
        self.show(&value);
        Told::Yes(Done::Changed)
    }
}
