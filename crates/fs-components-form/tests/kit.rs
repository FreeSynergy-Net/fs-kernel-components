//! The conformance rows run against one handle that has every capability, plus the cases no row sees.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fs_components_form::capability::{
    Candidates, Capabilities, ChoosesFrom, Destination, Done, Draft, DraftAt, Edge, Edges, Edits,
    GroupKey, Grouping, Groups, LinkKind, Links, Listing, OnTimeline, Order, Orders, PageSource,
    Pages, Paging, Pick, Picks, Report, Selection, ShowsMany, SpanWatch, TimeWindow, Told, Total,
    Zoom,
};
use fs_components_form::clock::FixedClock;
use fs_components_form::component::{
    ItemKey, Mounted, check_capabilities, check_renew, check_states, check_switch, check_withheld,
};
use fs_components_form::form_write::{
    FormWrite, Gesture, NoWrite, WriteArg, WriteDone, WriteRefused,
};
use fs_components_form::key::{Key, KeyEvent};
use fs_components_form::page_scope::{PageScope, ScopeListener, Subscription};
use fs_components_form::place_info::PlaceInfo;
use fs_components_form::roving::{Axis, next};
use fs_components_form::state::{Allowed, Aspect, HasState, Holding, Reason, StateName, States};
use fs_kernel_decision::{NeedKey, Needed, Pending, Ruling};
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{BasicKind, ValueKind, Written};
use fs_types::{BasicType, BasicValue, Page, PageCursor, Reference, TimeSpan, TimeSpec};

#[derive(Debug, Default)]
struct Counted(AtomicUsize);

impl PageScope for Counted {
    fn chosen(&self, _scope: &str) -> Option<String> {
        None
    }
    fn choose(&self, _scope: &str, _iri: Option<&str>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn listen(&self, _listener: ScopeListener) -> Subscription {
        Subscription::none()
    }
}

impl SpanWatch for Counted {
    fn shown(&self, _span: &TimeSpan) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// Takes everything and remembers it.
#[derive(Default)]
struct Taken(Mutex<Vec<(String, Vec<WriteArg>)>>);

impl FormWrite for Taken {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        true
    }
    fn send(
        &self,
        channel: &str,
        _record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        let mut sent = self.0.lock().expect("lock");
        sent.push((channel.to_owned(), args.to_vec()));
        Ok(WriteDone::default())
    }
    fn may_fire(&self, _gesture: Gesture<'_>, _record: Option<&str>) -> Result<(), WriteRefused> {
        Ok(())
    }
    fn fire(
        &self,
        gesture: Gesture<'_>,
        record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.send(gesture.trigger, record, args)
    }
}

struct Two;

impl PageSource for Two {
    fn page(&self, from: Option<&PageCursor>) -> Page<ItemKey> {
        Page {
            items: vec![item("p")],
            next: from.is_none().then(|| PageCursor("two words ".to_owned())),
        }
    }
}

impl Candidates for Two {
    fn find(&self, _typed: &Written, _from: Option<&PageCursor>) -> Page<ItemKey> {
        Page {
            items: Vec::new(),
            next: None,
        }
    }
}

struct All {
    many: Selection,
    grouping: Grouping,
    order: Order,
    edges: Edges,
    window: TimeWindow,
    picks: Picks,
    paging: Paging,
    draft: Draft,
    states: States,
}

fn all(sink: Arc<dyn FormWrite>, scope: Arc<Counted>, watch: Arc<Counted>) -> All {
    let text = BasicKind::of(BasicType::Text).expect("text");
    All {
        many: Selection::new(Arc::clone(&sink), Report::new(scope, &PlaceInfo::default())),
        grouping: Grouping::new(),
        order: Order::new(Arc::clone(&sink)),
        edges: Edges::new(),
        window: TimeWindow::new(
            Arc::new(FixedClock::at_day(0)),
            vec![Zoom::parse("week").expect("word")],
            watch,
        ),
        picks: Picks::new(Pick::Many, Arc::new(Two)),
        paging: Paging::new(Arc::new(Two)),
        draft: Draft::new(Arc::new(Leaf(text)), sink),
        states: States::new(),
    }
}

fn plain() -> All {
    all(Arc::new(NoWrite), Arc::default(), Arc::default())
}

struct Leaf(&'static BasicKind);

impl ValueKind for Leaf {
    fn name(&self) -> &fs_types::value_kind::ValueKindName {
        self.0.name()
    }
    fn standard(&self) -> &fs_types::value_kind::StandardName {
        self.0.standard()
    }
    fn parts(&self) -> &[fs_types::value_kind::Part] {
        &[]
    }
    fn check(
        &self,
        written: &Written,
    ) -> Result<fs_types::value_kind::Canonical, fs_types::TypeProblem> {
        self.0.check(written)
    }
}

impl Mounted for All {
    fn capabilities(&self) -> Capabilities<'_> {
        Capabilities {
            shows_many: Some(self),
            groups: Some(self),
            orders: Some(self),
            links: Some(self),
            on_timeline: Some(self),
            chooses_from: Some(self),
            pages: Some(self),
            edits: Some(self),
        }
    }
}

impl HasState for All {
    fn states(&self) -> &States {
        &self.states
    }
}

macro_rules! mixin {
    ($trait:ident, $get:ident, $type:ty, $field:ident) => {
        impl $trait for All {
            fn $get(&self) -> &$type {
                &self.$field
            }
        }
    };
}
mixin!(ShowsMany, many, Selection, many);
mixin!(Groups, grouping, Grouping, grouping);
mixin!(Orders, order, Order, order);
mixin!(Links, edges, Edges, edges);
mixin!(OnTimeline, window, TimeWindow, window);
mixin!(ChoosesFrom, picks, Picks, picks);
mixin!(Pages, paging, Paging, paging);
mixin!(Edits, draft, Draft, draft);

fn item(name: &str) -> ItemKey {
    ItemKey::Record(Reference::parse(&format!("https://example.org/{name}")).expect("iri"))
}

fn head(text: &str) -> GroupKey {
    let kind = BasicKind::of(BasicType::Text).expect("text");
    GroupKey::new(Some(kind.check(&Written::new(text)).expect("text")))
}

fn day(text: &str) -> TimeSpan {
    let at = TimeSpec::parse(text).expect("day");
    TimeSpan::new(Some(at.clone()), Some(at), None).expect("span")
}

fn edge(from: &str, to: &str) -> Edge {
    Edge {
        from: item(from),
        to: item(to),
        kind: LinkKind::parse("depends-on").expect("word"),
    }
}

fn before() -> Listing {
    Listing::new(vec![item("a"), item("b"), item("c")])
        .grouped(
            vec![head("open"), head("done")],
            HashMap::from([(item("a"), head("open")), (item("b"), head("done"))]),
        )
        .timed(HashMap::from([(item("b"), day("2026-12-01"))]))
        .linked(vec![edge("a", "b")])
}

fn after() -> Listing {
    Listing::new(vec![item("b"), item("c")])
        .grouped(
            vec![head("done")],
            HashMap::from([(item("b"), head("done"))]),
        )
        .timed(HashMap::from([(item("b"), day("2026-12-02"))]))
        .linked(vec![edge("b", "c")])
}

#[test]
fn every_row_is_green_for_a_handle_with_every_capability() {
    let handle = plain();
    assert_eq!(check_capabilities(&handle, &handle.capabilities()), []);
    assert_eq!(check_renew(&handle, &before(), &after()), []);
    let words = "default hover focus cursor pressed selected current checked expanded collapsed disabled unsupported \
                 busy invalid required readonly open editing locked hidden invisible withheld";
    let listed: Vec<StateName> = words
        .split_whitespace()
        .map(|w| StateName::parse(w).expect("word"))
        .collect();
    assert_eq!(check_states(&plain(), &listed), []);
    assert_eq!(check_withheld(&plain(), &plain()), []);
}

#[test]
fn a_switch_loses_no_view_state() {
    let (first, other, back) = (plain(), plain(), plain());
    for handle in [&first, &other, &back] {
        let _ = before().tell(handle);
    }
    let _ = first.select(&item("b"));
    let _ = first.collapse(&head("done"));
    let _ = first.choose(&item("c"));
    let _ = first.picks.narrow(&Written::new(" two  words\n"));
    let _ = first.go(&day("2026-12-09"));
    let _ = first.zoom(&Zoom::parse("week").expect("word"));
    let _ = first.load_more();
    let long = "x y\n".repeat(3000);
    let _ = first.type_in(&DraftAt::default(), &Written::new(&long));
    let at = DraftAt {
        item: Some(item("a")),
        part: None,
    };
    let _ = first.type_in(&at, &Written::new(""));
    assert_eq!(check_switch(&first, &other, &back), []);
    assert_eq!(back.draft.kept(&at), Some(Written::new("")));
    assert_eq!(
        back.draft.kept(&DraftAt::default()),
        Some(Written::new(&long))
    );
}

#[test]
fn scope_and_watch_are_told_once_per_change() {
    let (scope, watch) = (Arc::new(Counted::default()), Arc::new(Counted::default()));
    let handle = all(Arc::new(NoWrite), Arc::clone(&scope), Arc::clone(&watch));
    let _ = before().tell(&handle);
    let _ = handle.select(&item("a"));
    let _ = after().tell(&handle);
    let _ = after().tell(&handle);
    assert_eq!(scope.0.load(Ordering::SeqCst), 2, "select, then removal");
    let _ = handle.go(&day("2026-12-09"));
    let _ = handle.go(&day("2026-12-09"));
    assert_eq!(watch.0.load(Ordering::SeqCst), 1);
    assert_eq!(handle.today(), Told::Yes(Done::Changed));
}

#[test]
fn a_cycle_is_refused_and_what_goes_out_is_what_was_done() {
    let sink = Arc::new(Taken::default());
    let handle = all(sink.clone(), Arc::default(), Arc::default());
    allow(&handle);
    let _ = before().tell(&handle);
    assert!(matches!(handle.link(&edge("b", "a")), Told::No(_)));
    let _ = handle.lift(&item("a"));
    let to = Destination {
        group: Some(head("done")),
        lane: None,
        before: Some(item("c")),
    };
    assert_eq!(handle.put(&to), Told::Yes(Done::Changed));
    let at = DraftAt::default();
    let _ = handle.type_in(&at, &Written::new("new"));
    assert_eq!(handle.commit(&at), Told::Yes(Done::Changed));
    assert_eq!(handle.commit(&at), Told::Nothing);
    let channels: Vec<String> = sink
        .0
        .lock()
        .expect("lock")
        .iter()
        .map(|s| s.0.clone())
        .collect();
    assert_eq!(channels, ["drop", "change"]);
    assert_eq!(handle.paging.total(), Total::Unknown);
    let _ = handle.load_more();
    let _ = handle.load_more();
    assert_eq!(handle.paging.total(), Total::Known(2));
}

fn allow(handle: &All) {
    for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
        let _ = handle.tell(aspect, Ruling::Yes(Allowed));
    }
}

fn state(word: &str) -> StateName {
    StateName::parse(word).expect("word")
}

#[test]
fn a_handle_nobody_told_anything_allows_nothing() {
    let sink = Arc::new(Taken::default());
    let handle = all(sink.clone(), Arc::default(), Arc::default());
    assert!(!matches!(handle.holds(&state("hidden")), Holding::No));
    assert!(!matches!(handle.holds(&state("readonly")), Holding::No));
    assert!(matches!(handle.holds(&state("default")), Holding::No));
    let at = DraftAt::default();
    let _ = handle.type_in(&at, &Written::new("new"));
    assert_eq!(handle.commit(&at), Told::No(Reason::no_say()));
    assert!(sink.0.lock().expect("lock").is_empty());
}

#[test]
fn a_draft_is_not_written_while_a_state_forbids_it() {
    let sink = Arc::new(Taken::default());
    let handle = all(sink.clone(), Arc::default(), Arc::default());
    allow(&handle);
    let at = DraftAt::default();
    let _ = handle.type_in(&at, &Written::new("new"));
    let no = || Ruling::No(Reason::no_say());
    // hidden, readonly, and the three of `Use` (locked, unsupported, disabled share this path)
    for aspect in [Aspect::Show, Aspect::Use, Aspect::Write] {
        let _ = handle.tell(aspect, no());
        assert_eq!(handle.commit(&at), Told::No(Reason::no_say()), "{aspect:?}");
        let _ = handle.tell(aspect, Ruling::Yes(Allowed));
    }
    let wait = Pending::missing(Needed::of(NeedKey::fixed("test.answer")));
    let _ = handle.tell(Aspect::Write, Ruling::NotYet(wait.clone()));
    assert_eq!(handle.commit(&at), Told::NotYet(wait));
    let _ = handle.tell(Aspect::Write, Ruling::Yes(Allowed));
    assert!(sink.0.lock().expect("lock").is_empty());
    assert_eq!(handle.commit(&at), Told::Yes(Done::Changed));
    assert_eq!(sink.0.lock().expect("lock").len(), 1);
}

#[test]
fn what_is_written_is_the_canonical_text_of_the_kind() {
    let sink = Arc::new(Taken::default());
    let mut handle = all(sink.clone(), Arc::default(), Arc::default());
    let number = BasicKind::of(BasicType::Integer).expect("integer");
    handle.draft = Draft::new(Arc::new(Leaf(number)), sink.clone());
    allow(&handle);
    let at = DraftAt::default();
    let typed = Written::new("+007");
    let canonical = number.check(&typed).expect("a number");
    assert_ne!(canonical.as_str(), typed.as_str());
    let _ = handle.type_in(&at, &typed);
    assert_eq!(handle.commit(&at), Told::Yes(Done::Changed));
    assert_eq!(
        sink.0.lock().expect("lock").as_slice(),
        [(
            "change".to_owned(),
            vec![WriteArg::text("value", canonical.as_str())]
        )]
    );
}

/// Refuses the column `done`, and remembers what it was asked and told.
#[derive(Default)]
struct NotDone(Mutex<Vec<Vec<WriteArg>>>);

impl FormWrite for NotDone {
    fn can(&self, _channel: &str, _record: Option<&str>) -> bool {
        true
    }
    fn send(
        &self,
        _channel: &str,
        _record: Option<&str>,
        _args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        Ok(WriteDone::default())
    }
    fn may_fire_with(
        &self,
        _gesture: Gesture<'_>,
        _record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<(), WriteRefused> {
        self.0.lock().expect("lock").push(args.to_vec());
        if args.contains(&WriteArg::text("column", "done")) {
            return Err(WriteRefused::new("column-full"));
        }
        Ok(())
    }
    fn fire(
        &self,
        _gesture: Gesture<'_>,
        _record: Option<&str>,
        args: &[WriteArg],
    ) -> Result<WriteDone, WriteRefused> {
        self.0.lock().expect("lock").push(args.to_vec());
        Ok(WriteDone::default())
    }
}

#[test]
fn a_drop_is_asked_with_the_destination_it_is_done_with() {
    let sink = Arc::new(NotDone::default());
    let handle = all(sink.clone(), Arc::default(), Arc::default());
    let _ = before().tell(&handle);
    let _ = handle.lift(&item("a"));
    let to = |column: &str| Destination {
        group: Some(head(column)),
        lane: Some(head("mine")),
        before: Some(item("c")),
    };
    assert!(matches!(handle.order.may_go(&to("done")), Told::No(_)));
    assert_eq!(handle.order.may_go(&to("open")), Told::Yes(Done::Unchanged));
    let _ = handle.put(&to("open"));
    let said = sink.0.lock().expect("lock");
    assert_eq!(said[1], said[2]);
    assert_eq!(
        said[2],
        [
            WriteArg::text("column", "open"),
            WriteArg::text("lane", "mine"),
            WriteArg::text("before", "https://example.org/c"),
        ]
    );
}

#[test]
fn the_sets_move_by_the_one_roving_rule() {
    let skipped = next(3, Some(0), Key::Down, Axis::Vertical, false, &|i| i == 1);
    assert_eq!(skipped, Some(2));
    let handle = plain();
    let _ = before().tell(&handle);
    for (key, at) in [
        (Key::Down, "a"),
        (Key::Right, "b"),
        (Key::End, "c"),
        (Key::Down, "c"),
        (Key::Left, "b"),
        (Key::Home, "a"),
        (Key::Up, "a"),
    ] {
        let _ = handle.many.key(KeyEvent::new(key));
        assert_eq!(handle.many.current(), Some(item(at)), "{key:?}");
    }
}
