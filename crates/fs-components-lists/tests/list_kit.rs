//! The kit rows of the list (H-1 W2): `check_capabilities` on both mount paths (K-list-1, R3), the declared `has` against the
//! handle, `check_renew` (K-list-2), `check_states`, the end of the window (K-list-3) and a slow source (K-list-6).
//!
//! Pattern: Object Mother + Test Spy – one sample list, one port that counts the "more, please" it is told.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use fs_components_catalog::{BLOCK_FILES, BlockCatalog, BlockSpec, CONTRACT};
use fs_components_commands::TextKey;
use fs_components_core::flat::{FlatCtx, ValueOnFlat, Widget};
use fs_components_form::capability::{Capabilities, Done, Listing, PageSource, Told};
use fs_components_form::component::{
    ChooseComponent, ComponentChoice, ComponentRole, Content, ItemKey, Room, ShownValue,
    check_capabilities, check_renew, check_states,
};
use fs_components_form::form_read::FormInput;
use fs_components_form::form_write::NoWrite;
use fs_components_form::key::{Key, KeyEvent};
use fs_components_form::load_state::Load;
use fs_components_form::place_info::PlaceInfo;
use fs_components_form::state::{Reason, StateName};
use fs_components_lists::list::{
    List, ListComponent, ListItem, ListModel, MoreAsked, MountedList, PartSpec,
};
use fs_components_styles::StyleId;
use fs_components_words::Locale;
use fs_types::contract_name::CheckedName;
use fs_types::value_kind::{PartName, ValueKindName};
use fs_types::{Choice, Page, PageCursor};

use fs_components_form::form_view::DrawCtx;

struct NoPrimitives;

impl ChooseComponent<dyn ValueOnFlat> for NoPrimitives {
    fn choose(&self, _k: &ValueKindName, _r: &ComponentRole) -> ComponentChoice<dyn ValueOnFlat> {
        ComponentChoice::Unrendered(Reason::no_say())
    }
}

fn ctx() -> FlatCtx {
    FlatCtx {
        draw: DrawCtx::new(
            PlaceInfo::default(),
            (StyleId::Admin, false),
            Arc::new(str::to_owned),
            Locale::english(),
            Arc::new(NoWrite),
            Arc::new(|| FormInput {
                form: "rows@1.0.0".to_owned(),
                rows: Vec::new(),
                channels: Vec::new(),
                may: Vec::new(),
                load: Load::Ready,
                heads: None,
            }),
        ),
        components: Arc::new(NoPrimitives),
    }
}

fn key(word: &str) -> ItemKey {
    ItemKey::Choice(Choice::pick(word, &[word.to_owned()]).expect("a word"))
}

fn model(words: &[&str]) -> ListModel {
    let part = PartSpec::new(
        PartName::parse("title").expect("a part"),
        ValueKindName::parse("text").expect("a kind"),
        TextKey::new("list.title"),
    );
    let items = words
        .iter()
        .map(|w| {
            let value = ShownValue {
                kind: ValueKindName::parse("text").expect("a kind"),
                content: Content::Missing,
            };
            ListItem::new(key(w), value)
        })
        .collect();
    ListModel::new(vec![part], items).expect("distinct keys")
}

fn block() -> BlockSpec {
    let catalog = BlockCatalog::read(CONTRACT, BLOCK_FILES).expect("the contract reads");
    catalog.block("list").expect("the block list").clone()
}

/// Counts what it is told; the first page of the source has a next one, the second is the last.
#[derive(Default)]
struct Asked(AtomicUsize);

impl MoreAsked for Asked {
    fn asked(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

struct Pair {
    wait: Duration,
    entered: AtomicBool,
    /// What the list had asked when the read ended (set by the source itself, so no race with the next frame).
    asked_at_end: AtomicUsize,
    asked: Arc<Asked>,
}

impl PageSource for Pair {
    fn page(&self, from: Option<&PageCursor>) -> Page<ItemKey> {
        self.entered.store(true, Ordering::SeqCst);
        std::thread::sleep(self.wait);
        self.asked_at_end
            .store(self.asked.0.load(Ordering::SeqCst), Ordering::SeqCst);
        Page {
            items: vec![key("p")],
            next: from.is_none().then(|| PageCursor("two".to_owned())),
        }
    }
}

fn pair(wait: u64) -> Arc<Pair> {
    pair_of(wait, &Arc::default())
}

fn pair_of(wait: u64, asked: &Arc<Asked>) -> Arc<Pair> {
    Arc::new(Pair {
        asked_at_end: AtomicUsize::new(usize::MAX),
        asked: Arc::clone(asked),
        wait: Duration::from_millis(wait),
        entered: AtomicBool::new(false),
    })
}

fn list(asked: &Arc<Asked>, pages: Arc<Pair>) -> ListComponent {
    ListComponent::of(&block())
        .expect("the entry")
        .asking(asked.clone())
        .reading(pages)
}

/// Room for two rows: the window shows two of three known items.
const TWO_ROWS: Room = Room {
    width: 200.0,
    height: 64.0,
};

fn the_two(handle: &dyn MountedList<ListModel>) -> Capabilities<'_> {
    Capabilities {
        shows_many: Some(handle),
        pages: Some(handle),
        ..Capabilities::NONE
    }
}

#[test]
fn k_list_1_both_mount_paths_report_exactly_shows_many_and_pages() {
    let asked = Arc::default();
    let entry = list(&asked, pair(0));
    let by_model = entry.mount_model(model(&["a", "b", "c"]), ctx());
    let by_list = entry.mount_list(model(&["a", "b", "c"]), ctx());
    assert_eq!(check_capabilities(&*by_list, &the_two(&*by_list)), []);
    assert_eq!(check_capabilities(&*by_model, &the_two(&*by_list)), []);
    assert_eq!(
        by_model.capabilities().names(),
        by_list.capabilities().names()
    );
}

#[test]
fn k_list_1_the_declared_has_equals_the_implemented_both_ways() {
    let asked = Arc::default();
    let entry = list(&asked, pair(0));
    let handle = entry.mount_list(model(&["a"]), ctx());
    let reported: Vec<String> = handle
        .capabilities()
        .names()
        .iter()
        .map(|n| n.as_str().to_owned())
        .collect();
    let declared = |e: &ListComponent| -> Vec<String> {
        e.declares().iter().map(|k| k.as_str().to_owned()).collect()
    };
    assert_eq!(
        declared(&entry),
        reported,
        "the block says what the handle is"
    );
    // a block that declares one capability too many, or too few, is not equal
    let mut more = block();
    more.has
        .push(fs_types::KindKey::parse("links").expect("word"));
    let mut fewer = block();
    fewer.has.pop();
    for block in [more, fewer] {
        let other = ListComponent::of(&block).expect("the entry");
        assert_ne!(declared(&other), reported);
    }
}

#[test]
fn k_list_2_renew_keeps_current_and_selection_and_the_states_hold() {
    let asked = Arc::default();
    let handle = list(&asked, pair(0)).mount_list(model(&["a", "b", "c"]), ctx());
    let keys = |words: &[&str]| Listing::new(words.iter().map(|w| key(w)).collect());
    assert_eq!(
        check_renew(&*handle, &keys(&["a", "b", "c"]), &keys(&["b", "c", "d"])),
        []
    );
    let words = "default hover focus cursor pressed selected current checked expanded collapsed disabled unsupported \
                 busy invalid required readonly open editing locked hidden invisible withheld";
    let listed: Vec<StateName> = words
        .split_whitespace()
        .map(|w| StateName::parse(w).expect("word"))
        .collect();
    assert_eq!(check_states(&*handle, &listed), []);
}

#[test]
fn a_refreshed_model_tells_its_keys_to_the_selection() {
    let handle = list(&Arc::default(), pair(0)).mount_list(model(&["a", "b"]), ctx());
    assert_eq!(handle.many().items(), [key("a"), key("b")]);
    let _ = handle.select(&key("b"));
    let told = handle.refresh_model(model(&["b", "c"]));
    assert!(matches!(told, Told::Yes(_)));
    assert_eq!(handle.many().items(), [key("b"), key("c")]);
    assert_eq!(handle.many().selected().0, [key("b")]);
}

#[test]
fn k_list_3_the_end_of_the_window_asks_once_and_nothing_after_done() {
    let asked: Arc<Asked> = Arc::default();
    let handle = list(&asked, pair(0)).mount_list(model(&["a", "b", "c"]), ctx());
    let _ = handle.build(TWO_ROWS);
    assert_eq!(asked.0.load(Ordering::SeqCst), 0, "the end is not in view");
    let _ = handle.key(KeyEvent::new(Key::End));
    let _ = handle.build(TWO_ROWS);
    let _ = handle.build(TWO_ROWS);
    assert_eq!(asked.0.load(Ordering::SeqCst), 1, "asked once, then NotYet");
    // the host loads a page on its worker and tells the new listing: a new state, a new ask
    assert_eq!(handle.load_more(), Told::Yes(Done::Changed));
    let _ = handle.refresh_model(model(&["a", "b", "c", "d"]));
    let _ = handle.build(TWO_ROWS);
    let _ = handle.key(KeyEvent::new(Key::End));
    let _ = handle.build(TWO_ROWS);
    assert_eq!(asked.0.load(Ordering::SeqCst), 2);
    assert_eq!(handle.load_more(), Told::Yes(Done::Changed));
    assert_eq!(handle.paging().load(), Load::Ready);
    let _ = handle.build(TWO_ROWS);
    assert_eq!(asked.0.load(Ordering::SeqCst), 2, "nothing after Done");
    assert_eq!(handle.load_more(), Told::Yes(Done::Unchanged));
}

#[test]
fn k_list_6_a_slow_source_never_stops_the_frames_and_a_second_request_is_not_yet() {
    let asked: Arc<Asked> = Arc::default();
    let source = pair_of(300, &asked);
    let handle = list(&asked, source.clone()).mount_list(model(&["a", "b", "c"]), ctx());
    let finished = AtomicBool::new(false);
    let mut frames = 0;
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let _ = handle.load_more();
            finished.store(true, Ordering::SeqCst);
        });
        while !source.entered.load(Ordering::SeqCst) {
            std::thread::yield_now();
        }
        assert!(
            matches!(handle.load_more(), Told::NotYet(_)),
            "a page is under way"
        );
        while !finished.load(Ordering::SeqCst) {
            let _ = handle.build(Room {
                width: 200.0,
                height: 96.0,
            });
            frames += 1;
        }
    });
    assert!(frames > 1, "frames kept coming while the page was read");
    assert_eq!(
        source.asked_at_end.load(Ordering::SeqCst),
        1,
        "one request while the page was read, the rest NotYet"
    );
}
