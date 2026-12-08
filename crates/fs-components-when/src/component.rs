//! The block `when-input` on the component base (CV-3): a [`Primitive`] that draws ONE value of time and edits it through
//! the shared [`Draft`].
//!
//! Pattern: Adapter – the face made by the old path ([`crate::WhenInput::of`], kept as it is) stands behind the family
//! traits `ValueOnFlat` + `Edits`; the value kind's name finds its object in the same registry ([`crate::kinds`]), so no
//! `match` over the kinds is added. What is typed goes into the [`Draft`] (the one draft logic, `ValueKind::check` for the
//! problem); the states are kept by [`States`] and told from outside, never decided here: `hidden` draws nothing, `withheld`
//! says why and offers no input, anything else that forbids writing draws the stored value to read.

use std::marker::PhantomData;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use blinc_layout::div::{Div, div};
use fs_components_core::flat::{
    FlatComponent, FlatCtx, MountedFlat, MountedFlatValue, Primitive, ValueOnFlat,
};
use fs_components_form::capability::{Capabilities, Done, Draft, DraftAt, Edits, Told};
use fs_components_form::component::{
    CommandSlot, Component, ComponentName, ComponentRole, Content, Family, Mounted, MountedValue,
    Room, Serves, ShownValue,
};
use fs_components_form::state::{Decided, HasState, Reason, States};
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

/// Pattern: Protection Proxy – what the face types reaches the draft only while the value may be written.
#[derive(Clone)]
struct Typing {
    draft: Arc<Draft>,
    states: Arc<States>,
}

impl Typing {
    fn takes(&self, text: &str) {
        if matches!(self.states.writable(), Told::Yes(_)) {
            let _told = self.draft.type_in(&DraftAt::default(), &Written::new(text));
        }
    }
}

/// Pattern: Composite (instance) – one mounted time input: its face, its draft, its states.
struct MountedWhen<M: SmallMonth> {
    setup: WhenSetup,
    shown: Mutex<Option<Arc<dyn WhenFace>>>,
    kind: ValueKindName,
    stored: Mutex<String>,
    draft: Arc<Draft>,
    states: Arc<States>,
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
            kind: value.kind.clone(),
            stored: Mutex::new(String::new()),
            draft: Arc::new(Draft::new(kind, Arc::clone(&ctx.draw.write))),
            states: Arc::new(States::new()),
            month: PhantomData,
        };
        mounted.show(value);
        mounted
    }

    /// Make the face for `value` (the old path), typing every change into the draft before the host is told.
    fn show(&self, value: &ShownValue) {
        // a withheld value is told to the states here too, so it is never drawn as an empty input
        let _told = self.states.shown(value);
        *self.stored.lock().unwrap_or_else(PoisonError::into_inner) = text_of(value);
        let latest: Arc<OnceLock<Arc<dyn WhenFace>>> = Arc::new(OnceLock::new());
        let typing = Typing {
            draft: Arc::clone(&self.draft),
            states: Arc::clone(&self.states),
        };
        let (read, host) = (Arc::clone(&latest), Arc::clone(&self.setup.changed));
        let setup = self
            .setup
            .clone()
            .value(&text_of(value))
            .on_change(move || {
                if let Some(face) = read.get() {
                    typing.takes(&face.text());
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

impl<M: SmallMonth + 'static> MountedWhen<M> {
    /// There is a value, not for this reader: why, and no input.
    fn withheld(&self, reason: &Reason) -> Div {
        let look = self.setup.look;
        let why = self.setup.say.say(reason.text().as_str());
        div().class("fs-when-withheld").child(look.text(
            why,
            look.style.text.caption,
            look.palette().text_weak,
        ))
    }

    /// The stored value to read.
    fn read_only(&self) -> Div {
        let stored = self.stored.lock().unwrap_or_else(PoisonError::into_inner);
        let shown = kinds::registry::<M>()
            .iter()
            .find(|kind| kind.name().as_ref() == Some(&self.kind))
            .map_or_else(div, |kind| kind.read_only(&stored, &self.setup));
        div()
            .class("fs-when-readonly")
            .attr("aria-readonly", "true")
            .child(shown)
    }
}

impl<M: SmallMonth + 'static> MountedFlat for MountedWhen<M> {
    fn build(&self, _room: Room) -> Div {
        let decided = self.states.decided();
        if decided.iter().any(|held| matches!(held, Decided::Hidden)) {
            return div();
        }
        let withheld = decided.iter().find_map(|held| match held {
            Decided::Withheld(reason) => Some(reason),
            _ => None,
        });
        if let Some(reason) = withheld {
            return self.withheld(reason);
        }
        if !matches!(self.states.writable(), Told::Yes(_)) {
            return self.read_only();
        }
        self.shown
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map_or_else(div, |face| face.build())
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

#[cfg(test)]
mod tests {
    use fs_components_form::form_write::NoWrite;
    use fs_components_form::state::{Allowed, Aspect};
    use fs_kernel_decision::Ruling;
    use fs_types::BasicType;

    use super::*;

    #[test]
    fn what_the_face_types_is_skipped_while_the_value_may_not_be_written() {
        let date = BasicKind::of(BasicType::Date).expect("a leaf for date");
        let typing = Typing {
            draft: Arc::new(Draft::new(Arc::new(LeafKind(date)), Arc::new(NoWrite))),
            states: Arc::new(States::new()),
        };
        let at = DraftAt::default();
        typing.takes("2026-12-10");
        assert!(typing.draft.kept(&at).is_none(), "nobody had a say");
        for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
            let _told = typing.states.tell(aspect, Ruling::Yes(Allowed));
        }
        typing.takes("2026-12-10");
        assert!(typing.draft.kept(&at).is_some());
    }
}
