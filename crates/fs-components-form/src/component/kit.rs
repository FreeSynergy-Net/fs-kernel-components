//! The conformance rows of the capabilities, run by the test of every implementor.
//!
//! Pattern: Template Method – the kit fixes the steps, the implementor gives the element.

use fs_kernel_decision::{NeedKey, Needed, Pending, Ruling};
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{BasicKind, ValueKind, ValueKindName, Written};
use fs_types::{BasicType, TimeSpan, TimeSpec, TypeProblem};

use super::{Content, ItemKey, Mounted, ShownValue, ViewState, word_name};
use crate::capability::{Capabilities, ChoosesFrom, Done, DraftAt, Listing, Picked, Told};
use crate::state::{
    Allowed, Aspect, Decided, HasState, Holding, Interaction, Presence, Reason, StateName,
};

word_name!(
    /// A capability by name: the field of [`Capabilities`], in kebab case (`shows-many`).
    CapabilityName
);

/// Pattern: Value Object – what a kit row found. A closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KitFault {
    /// A listed state was told and does not hold (A3.4).
    NotHeld(StateName),
    /// A state holds with another reason than the one told (A3.4).
    ReasonLost(StateName),
    /// A switch of component changed the shared view state (A2.5).
    ViewChanged,
    /// What the element reports is not what it implements.
    CapabilitiesWrong,
    /// A capability does not read back what the last read said, or lost view state over it (A6.1).
    NotRenewed(CapabilityName),
    /// The state holds and a draft was written all the same.
    NotRefused(StateName),
}

/// How the kit makes one state of the contract hold.
enum Row {
    Ruled(Aspect, Ruling<Allowed, Reason>),
    Sensed(Interaction, Presence),
    Hidden(Reason),
    Nothing,
}

/// The row of a contract word; `None` = not a word of the vocabulary.
fn row(word: &str) -> Option<Row> {
    let no = |aspect, status| Row::Ruled(aspect, Ruling::No(Reason::refused(status, "kit")));
    let on = |state| Row::Sensed(state, Presence::On);
    Some(match word {
        "hidden" => no(Aspect::Show, 409),
        "disabled" => no(Aspect::Use, 409),
        "unsupported" => no(Aspect::Use, 501),
        "locked" => no(Aspect::Use, 403),
        "readonly" => no(Aspect::Write, 403),
        "invalid" => no(Aspect::Value, 409),
        "busy" => Row::Ruled(
            Aspect::Use,
            Ruling::NotYet(Pending::missing(Needed::of(NeedKey::fixed("kit.answer")))),
        ),
        "withheld" => Row::Hidden(Reason::refused(403, "kit")),
        "hover" => on(Interaction::Hover),
        "focus" => on(Interaction::Focus),
        "cursor" => on(Interaction::Cursor),
        "pressed" => on(Interaction::Pressed),
        "editing" => on(Interaction::Editing),
        "selected" => on(Interaction::Selected),
        "current" => on(Interaction::Current),
        "checked" => on(Interaction::Checked),
        "expanded" => on(Interaction::Expanded),
        "collapsed" => Row::Sensed(Interaction::Expanded, Presence::Off),
        "open" => on(Interaction::Open),
        "required" => on(Interaction::Required),
        "invisible" => on(Interaction::Invisible),
        "default" => Row::Nothing,
        _ => return None,
    })
}

/// A value of the kind `text` with `content`, to tell a state row with.
fn sample(content: Content) -> Option<ShownValue> {
    let kind: &ValueKindName = BasicKind::of(BasicType::Text)?.name();
    Some(ShownValue {
        kind: kind.clone(),
        content,
    })
}

/// The host's yes about being there, being used and being written.
fn allow(element: &dyn HasState) {
    for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
        let _told = element.tell(aspect, Ruling::Yes(Allowed));
    }
}

/// A fresh element, nobody had a say: it holds `hidden` and `readonly`, never `default`.
fn untold(element: &dyn HasState) -> Vec<KitFault> {
    [("hidden", true), ("readonly", true), ("default", false)]
        .into_iter()
        .filter_map(|(word, held)| Some((StateName::parse(word).ok()?, held)))
        .filter(|(name, held)| matches!(element.holds(name), Holding::No) == *held)
        .map(|(name, _)| KitFault::NotHeld(name))
        .collect()
}

/// A3.4: every state of the block's `listed` is told through its ruling and read back with its reason; `Nothing` on `Use`
/// gives `hidden`, never `disabled`. Give a FRESH element: first it is checked that an untold one allows nothing.
#[must_use]
pub fn check_states(element: &dyn HasState, listed: &[StateName]) -> Vec<KitFault> {
    let states = element.states();
    let mut faults = untold(element);
    allow(element);
    for name in listed {
        let Some(row) = row(name.as_str()) else {
            faults.push(KitFault::NotHeld(name.clone()));
            continue;
        };
        let told = match &row {
            Row::Ruled(aspect, ruling) => {
                let _told = element.tell(*aspect, ruling.clone());
                match ruling {
                    // `hidden` carries no reason: nothing is drawn that could say it
                    Ruling::No(reason) if *aspect != Aspect::Show => Some(reason.clone()),
                    _ => None,
                }
            }
            Row::Sensed(state, presence) => {
                let _told = states.sense(*state, *presence);
                None
            }
            Row::Hidden(reason) => {
                if let Some(value) = sample(Content::Withheld(reason.clone())) {
                    let _told = states.shown(&value);
                }
                Some(reason.clone())
            }
            Row::Nothing => None,
        };
        match element.holds(name) {
            Holding::No => faults.push(KitFault::NotHeld(name.clone())),
            Holding::Decided(decided) if told.is_some() && decided.reason() != told.as_ref() => {
                faults.push(KitFault::ReasonLost(name.clone()));
            }
            _ => {}
        }
        // take it back before the next row
        match row {
            Row::Ruled(aspect, _) => {
                let _told = element.tell(aspect, Ruling::Yes(Allowed));
            }
            Row::Sensed(state, _) => {
                let _told = states.sense(state, Presence::Off);
            }
            Row::Hidden(_) => {
                if let Some(value) = sample(Content::Missing) {
                    let _told = states.shown(&value);
                }
            }
            Row::Nothing => {}
        }
    }
    let _told = element.tell(Aspect::Use, Ruling::Nothing);
    let decided = states.decided();
    if !decided.iter().any(|d| matches!(d, Decided::Hidden))
        || decided.iter().any(|d| matches!(d, Decided::Disabled(_)))
    {
        faults.extend(StateName::parse("hidden").ok().map(KitFault::NotHeld));
    }
    let _told = element.tell(Aspect::Use, Ruling::Yes(Allowed));
    faults
}

/// A6.3: a withheld value makes `element` hold `withheld` with its reason, a value read again takes it away, and
/// `child` never inherits it.
#[must_use]
pub fn check_withheld(element: &dyn HasState, child: &dyn HasState) -> Vec<KitFault> {
    let (Ok(name), reason) = (StateName::parse("withheld"), Reason::refused(403, "kit")) else {
        return Vec::new();
    };
    let (Some(withheld), Some(shown)) = (
        sample(Content::Withheld(reason.clone())),
        sample(Content::Missing),
    ) else {
        return vec![KitFault::NotHeld(name)];
    };
    let mut faults = Vec::new();
    let _told = withheld.tell(element);
    match element.holds(&name) {
        Holding::Decided(decided @ Decided::Withheld(_)) => {
            if decided.reason() != Some(&reason) {
                faults.push(KitFault::ReasonLost(name.clone()));
            }
        }
        _ => faults.push(KitFault::NotHeld(name.clone())),
    }
    let _told = child.inherit(element);
    if !matches!(child.holds(&name), Holding::No) {
        faults.push(KitFault::NotHeld(name.clone()));
    }
    // allowed in every aspect, so that only `withheld` can refuse; an emptied draft is checked by no kind
    allow(element);
    if let Some(edits) = element.capabilities().edits {
        let at = DraftAt::default();
        let _told = edits.type_in(&at, &Written::new(""));
        if !matches!(edits.commit(&at), Told::No(_)) || edits.draft().kept(&at).is_none() {
            faults.push(KitFault::NotRefused(name.clone()));
        }
        let _told = edits.discard(&at);
    }
    let _told = shown.tell(element);
    if !matches!(element.holds(&name), Holding::No) {
        faults.push(KitFault::NotHeld(name));
    }
    faults
}

/// The shared view state of each reported capability, in field order.
fn kept(capabilities: &Capabilities<'_>) -> [Option<ViewState>; 8] {
    [
        capabilities.shows_many.map(|c| c.many().keep()),
        capabilities.groups.map(|c| c.grouping().keep()),
        capabilities.orders.map(|c| c.order().keep()),
        capabilities.links.map(|c| c.edges().keep()),
        capabilities.on_timeline.map(|c| c.window().keep()),
        capabilities.chooses_from.map(|c| c.picks().keep()),
        capabilities.pages.map(|c| c.paging().keep()),
        capabilities.edits.map(|c| c.draft().keep()),
    ]
}

/// Hand each reported capability what was kept for it.
fn take_over(capabilities: &Capabilities<'_>, views: &[Option<ViewState>; 8]) {
    let [many, groups, orders, links, window, picks, paging, draft] = views;
    let _told = (
        capabilities
            .shows_many
            .zip(many.as_ref())
            .map(|(c, v)| c.many().take_over(v)),
        capabilities
            .groups
            .zip(groups.as_ref())
            .map(|(c, v)| c.grouping().take_over(v)),
        capabilities
            .orders
            .zip(orders.as_ref())
            .map(|(c, v)| c.order().take_over(v)),
        capabilities
            .links
            .zip(links.as_ref())
            .map(|(c, v)| c.edges().take_over(v)),
        capabilities
            .on_timeline
            .zip(window.as_ref())
            .map(|(c, v)| c.window().take_over(v)),
        capabilities
            .chooses_from
            .zip(picks.as_ref())
            .map(|(c, v)| c.picks().take_over(v)),
        capabilities
            .pages
            .zip(paging.as_ref())
            .map(|(c, v)| c.paging().take_over(v)),
        capabilities
            .edits
            .zip(draft.as_ref())
            .map(|(c, v)| c.draft().take_over(v)),
    );
}

/// A2.5: `first` has a set view state; after handing it to `other` and on to `back` (the first component again) it is the
/// same at every step. What a component in between does not have is carried past it; what only `first` parks comes back
/// to `back`.
#[must_use]
pub fn check_switch(first: &dyn Mounted, other: &dyn Mounted, back: &dyn Mounted) -> Vec<KitFault> {
    let carried = kept(&first.capabilities());
    let parked = first.parked();
    let mut faults = Vec::new();
    for next in [other, back] {
        let capabilities = next.capabilities();
        take_over(&capabilities, &carried);
        let lost = kept(&capabilities)
            .iter()
            .zip(&carried)
            .any(|(now, was)| matches!((now, was), (Some(now), Some(was)) if now != was));
        if lost {
            faults.push(KitFault::ViewChanged);
        }
    }
    let _told = back.unpark(&parked);
    if back.parked() != parked {
        faults.push(KitFault::ViewChanged);
    }
    faults
}

/// Every capability trait the element implements is reported by it, nothing else: `implemented` is filled by the test with
/// one entry per trait the type implements.
#[must_use]
pub fn check_capabilities(element: &dyn Mounted, implemented: &Capabilities<'_>) -> Vec<KitFault> {
    let reported = |c: &Capabilities<'_>| kept_names(c);
    if reported(&element.capabilities()) == reported(implemented) {
        Vec::new()
    } else {
        vec![KitFault::CapabilitiesWrong]
    }
}

/// Which of the eight are there.
fn kept_names(c: &Capabilities<'_>) -> [bool; 8] {
    [
        c.shows_many.is_some(),
        c.groups.is_some(),
        c.orders.is_some(),
        c.links.is_some(),
        c.on_timeline.is_some(),
        c.chooses_from.is_some(),
        c.pages.is_some(),
        c.edits.is_some(),
    ]
}

/// A6.1 and A6.2: tell `before`, select, collapse, choose and carry something, tell `after`: every reported capability
/// reads `after` back, view state survives, and telling `after` again changes nothing. Give an `after` that lacks a
/// selected item, lacks a group head and changes a span. That a `PageScope` and a `SpanWatch` are told exactly once is
/// not seen through the handle: the implementor's test counts it at its own ports.
#[must_use]
pub fn check_renew(handle: &dyn HasState, before: &Listing, after: &Listing) -> Vec<KitFault> {
    let capabilities = handle.capabilities();
    let _told = before.tell(handle);
    // the item that will vanish, if one does
    let leaving: Option<&ItemKey> = before
        .items()
        .iter()
        .find(|item| !after.items().contains(item))
        .or_else(|| before.items().first());
    if let Some(item) = leaving {
        let _told = (
            capabilities.shows_many.map(|c| c.select(item)),
            capabilities.orders.map(|c| c.lift(item)),
            capabilities.chooses_from.map(|c| c.choose(item)),
        );
    }
    if let Some(head) = before.heads().first() {
        let _told = capabilities.groups.map(|c| c.collapse(head));
    }
    let selected: Vec<ItemKey> = capabilities.shows_many.map_or_else(Vec::new, |c| {
        let mut kept = c.many().selected().0;
        kept.retain(|item| after.items().contains(item));
        kept
    });
    let collapsed = capabilities.groups.map(|c| c.grouping().keep());
    let chosen: Option<Picked> = capabilities.chooses_from.map(ChoosesFrom::chosen);

    let _told = after.tell(handle);
    let mut broken: Vec<&str> = Vec::new();
    if let Some(c) = capabilities.shows_many {
        let many = c.many();
        let current_there = many
            .current()
            .is_none_or(|item| after.items().contains(&item));
        if many.items() != after.items() || many.selected().0 != selected || !current_there {
            broken.push("shows-many");
        }
    }
    if let Some(c) = capabilities.groups {
        let grouping = c.grouping();
        let members = after
            .items()
            .iter()
            .all(|item| grouping.group_of(item).as_ref() == after.member_of().get(item));
        if grouping.heads() != after.heads() || !members || Some(grouping.keep()) != collapsed {
            broken.push("groups");
        }
    }
    if let Some(c) = capabilities.orders
        && c.order()
            .carried()
            .is_some_and(|item| !after.items().contains(&item))
    {
        broken.push("orders");
    }
    if let Some(c) = capabilities.links {
        let all = after.items().iter().all(|item| {
            let said = after
                .edges()
                .iter()
                .filter(|edge| &edge.from == item || &edge.to == item);
            c.edges().of(item).iter().eq(said)
        });
        if !all {
            broken.push("links");
        }
    }
    if let Some(c) = capabilities.on_timeline {
        let window = c.window();
        let spans = after
            .items()
            .iter()
            .all(|item| window.span_of(item).as_ref() == after.spans().get(item));
        let span = another(&window.shown());
        let went = span.is_none_or(|span| {
            c.go(&span) == Told::Yes(Done::Changed) && c.go(&span) == Told::Yes(Done::Unchanged)
        });
        if !spans || !went {
            broken.push("on-timeline");
        }
    }
    if let Some(c) = capabilities.chooses_from {
        let expected = after.chosen().cloned().or(chosen);
        if Some(c.chosen()) != expected {
            broken.push("chooses-from");
        }
    }
    let again = after.tell(handle);
    if again != Told::Yes(Done::Unchanged) {
        broken.push("listing");
    }
    broken
        .into_iter()
        .filter_map(|name| CapabilityName::parse(name).ok())
        .map(KitFault::NotRenewed)
        .collect()
}

/// A span of one day that is not `shown`.
fn another(shown: &TimeSpan) -> Option<TimeSpan> {
    let day = |text: &str| -> Result<TimeSpan, TypeProblem> {
        let at = TimeSpec::parse(text)?;
        TimeSpan::new(Some(at.clone()), Some(at), None)
    };
    [day("2000-01-01"), day("2000-01-02")]
        .into_iter()
        .flatten()
        .find(|span| span != shown)
}
