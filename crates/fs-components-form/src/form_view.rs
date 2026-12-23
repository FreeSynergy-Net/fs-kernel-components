//! The neutral entry of a component that draws a form: the roots [`FormView`] and [`Mounted`], [`DrawCtx`] (what the host gives besides the data) and
//! [`said_or`]. The toolkit extensions (`BlincFormView`, `BlincMounted`) live in `fs-components-core`. Reading comes in as
//! [`FormInput`], writing goes out through [`FormWrite`], texts through `say` (MF2 keys), the look only as a style and the scheme.
//!
//! Pattern: Extension Interface (the roots `FormView` and `Mounted` are neutral, the toolkit extends them) + Parameter Object with Dependency Injection – `DrawCtx` carries the date names and the clock as fields, there is no global access.

use std::sync::Arc;

use fs_components_styles::{Style, StyleId};
use fs_kernel_mf2::NeutralDateNames;
use fs_kernel_types::{Clock, SystemClock};
use fs_kernel_words::{DateNames, Locale};

use crate::contents::{Contents, NoContents};
use crate::drive::{Drive, InlineDrive};
use crate::form_read::FormInput;
use crate::form_write::FormWrite;
use crate::keymap::{KeyMap, NoObjectActions, ObjectActions};
use crate::overlays::{NoOverlays, Overlays};
use crate::page_scope::{NoScope, PageScope};
use crate::tile_port::{NoTilePort, TilePort};
use crate::view_choice::{ViewChoice, ViewName};
use crate::viewer::Viewer;
use fs_kernel_types::CheckedName;

pub use crate::place_info::PlaceInfo;

/// What the host gives a component besides the data.
#[derive(Clone)]
#[non_exhaustive]
pub struct DrawCtx {
    /// The place of the component: the view (`month|week|day|agenda`) and the variant (`compact|color-N`) the place asks for. The
    /// host reads them from the place declaration (`view=`, `variant=`); `None` = the contract default of the component, no special case.
    pub place: PlaceInfo,
    /// The style and whether it is dark (asked by the host at every drawing; nothing else about the look is passed).
    pub look: (StyleId, bool),
    /// The style to draw with. For a built-in style it is the one of `look.0`; a theme read from a file keeps `look.0` as the
    /// built-in it is derived from. A view takes its colours and measures from here ([`DrawCtx::with_style`]).
    pub style: &'static Style,
    /// A translation key in, the sentence out; a missing key comes back as itself.
    pub say: Arc<dyn Fn(&str) -> String + Send + Sync>,
    /// The language of the reader (for the words a component brings itself, like the buttons of a dialog).
    pub locale: Locale,
    /// The write side: every control is drawn locked when `can` says no. [`crate::form_write::NoWrite`] locks all.
    pub write: Arc<dyn FormWrite>,
    /// The form read again: a component calls it after an accepted write to show what the module now says.
    pub reread: Arc<dyn Fn() -> FormInput + Send + Sync>,
    /// The names of weekdays and months, the titles of months and days, and the first day of the week, in the language of
    /// `locale` (CLDR over ICU4X, from the same language package as the texts). The host builds it ONCE per language
    /// (`fs_kernel_mf2::date_names`); the setting `fs.shell.week-start` comes in as `-u-fw-<day>` of the locale
    /// (`fs_kernel_words::with_week_start`). A component never holds a table of such words. [`DrawCtx::new`] gives the
    /// neutral names (ISO forms, week on Monday); [`DrawCtx::with_dates`] replaces them.
    pub dates: Arc<dyn DateNames>,
    /// What "now" is: a component reads the day of today from here and never from the system time. [`DrawCtx::new`] gives
    /// [`SystemClock`]; the host replaces it ([`DrawCtx::with_clock`]) with the clock of its data (sample data, `--sample-now`,
    /// pictures). The day is UTC (the zone is not part of the context yet).
    pub clock: Arc<dyn Clock>,
    /// The menus, dialogs and toasts of the window. [`DrawCtx::new`] gives [`NoOverlays`] (nothing opens); the host replaces it
    /// ([`DrawCtx::with_overlays`]).
    pub overlays: Arc<dyn Overlays>,
    /// What the reader chose on this page: a list reports its choice here. [`DrawCtx::new`] gives [`NoScope`] (nothing is chosen); the
    /// host replaces it ([`DrawCtx::with_page_scope`]).
    pub scope: Arc<dyn PageScope>,
    /// The view choice of the window, when the host has one ([`DrawCtx::with_view_choice`]); read it through
    /// [`DrawCtx::view_choice`], which knows whether this place follows it.
    window_views: Option<Arc<ViewChoice>>,
    /// The content a record refers to (a picture by its reference): resolved by the host, never fetched by a block.
    /// [`DrawCtx::new`] gives [`NoContents`] (nothing resolves); the host replaces it ([`DrawCtx::with_contents`]).
    pub contents: Arc<dyn Contents>,
    /// What a key means to a kind of widget (data: default, per kind, person). [`DrawCtx::new`] gives the standard map
    /// ([`KeyMap::standard`]); the host replaces it ([`DrawCtx::with_keymap`]) with a person's layer laid over it.
    pub keymap: Arc<KeyMap>,
    /// The port a key of the family `object-action` (`delete`, `open`) starts the bound workflow through, like the button does.
    /// [`DrawCtx::new`] gives [`NoObjectActions`] (such a key starts nothing); the host replaces it ([`DrawCtx::with_object_actions`]).
    pub object_actions: Arc<dyn ObjectActions>,
    /// Who reads the page and in which zone ([`DrawCtx::with_viewer`]): what "mine" and "midnight" mean. [`DrawCtx::new`] gives none
    /// (nothing is mine, days are cut at UTC midnight); the host replaces it.
    pub viewer: Option<Viewer>,
    /// Where a map component gets its tile source ([`DrawCtx::with_tiles`]); read it through [`DrawCtx::tiles`].
    tiles: Arc<dyn TilePort>,
    /// The host that runs the futures a component hands over ([`DrawCtx::with_drive`]); read it through [`DrawCtx::drive`].
    drive: Arc<dyn Drive>,
}

impl DrawCtx {
    /// A context with the neutral date names (no language package): what a test or a host without date data gets. `look` is the style the host
    /// drew with (it comes from the host: reading the Admin style needs a CSS parser, which this neutral crate does not carry) and whether it is dark.
    #[must_use]
    pub fn new(
        place: PlaceInfo,
        look: (&'static Style, bool),
        say: Arc<dyn Fn(&str) -> String + Send + Sync>,
        locale: Locale,
        write: Arc<dyn FormWrite>,
        reread: Arc<dyn Fn() -> FormInput + Send + Sync>,
    ) -> Self {
        Self {
            place,
            look: (look.0.id, look.1),
            style: look.0,
            say,
            locale,
            write,
            reread,
            dates: Arc::new(NeutralDateNames),
            clock: Arc::new(SystemClock),
            overlays: Arc::new(NoOverlays),
            scope: Arc::new(NoScope),
            window_views: None,
            contents: Arc::new(NoContents),
            keymap: KeyMap::standard(),
            object_actions: Arc::new(NoObjectActions),
            viewer: None,
            tiles: Arc::new(NoTilePort),
            drive: Arc::new(InlineDrive),
        }
    }

    /// The same context drawn with `style` (a theme read from a file, or a built-in one); `look.0` follows it.
    #[must_use]
    pub fn with_style(mut self, style: &'static Style) -> Self {
        self.look.0 = style.id;
        self.style = style;
        self
    }

    /// The same context with the date names of the language (Dependency Injection: the host passes them in).
    #[must_use]
    pub fn with_dates(mut self, dates: Arc<dyn DateNames>) -> Self {
        self.dates = dates;
        self
    }

    /// The same context with another clock (Dependency Injection: a fixed one for a test or a picture, the one of the sample data).
    #[must_use]
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// The same context with the overlays of the window (Dependency Injection: the host passes them in).
    #[must_use]
    pub fn with_overlays(mut self, overlays: Arc<dyn Overlays>) -> Self {
        self.overlays = overlays;
        self
    }

    /// The same context with the tile port of the host (Dependency Injection: where a map component asks for its source).
    #[must_use]
    pub fn with_tiles(mut self, tiles: Arc<dyn TilePort>) -> Self {
        self.tiles = tiles;
        self
    }

    /// The same context with the host that runs the futures of a component ([`InlineDrive`] until then).
    #[must_use]
    pub fn with_drive(mut self, drive: Arc<dyn Drive>) -> Self {
        self.drive = drive;
        self
    }

    /// The tile port of the host ([`NoTilePort`] until the host gives one).
    #[must_use]
    pub fn tiles(&self) -> Arc<dyn TilePort> {
        Arc::clone(&self.tiles)
    }

    /// The host that runs the futures of a component.
    #[must_use]
    pub fn drive(&self) -> Arc<dyn Drive> {
        Arc::clone(&self.drive)
    }

    /// The same context with the scope of the page (Dependency Injection: where the lists report what the reader chose).
    #[must_use]
    pub fn with_page_scope(mut self, scope: Arc<dyn PageScope>) -> Self {
        self.scope = scope;
        self
    }

    /// The same context with the content accessor of the host (Dependency Injection: how a reference becomes bytes).
    #[must_use]
    pub fn with_contents(mut self, contents: Arc<dyn Contents>) -> Self {
        self.contents = contents;
        self
    }

    /// The same context with a key map (Dependency Injection: the standard map with the person's chords laid over it).
    #[must_use]
    pub fn with_keymap(mut self, keymap: Arc<KeyMap>) -> Self {
        self.keymap = keymap;
        self
    }

    /// The same context with the port a key of an object action starts its bound workflow through.
    #[must_use]
    pub fn with_object_actions(mut self, objects: Arc<dyn ObjectActions>) -> Self {
        self.object_actions = objects;
        self
    }

    /// The same context with the reader of the page (Dependency Injection: the host passes them in).
    #[must_use]
    pub fn with_viewer(mut self, viewer: Viewer) -> Self {
        self.viewer = Some(viewer);
        self
    }

    /// The same context with the view choice of the window (Dependency Injection: ONE per window, owned by the host).
    #[must_use]
    pub fn with_view_choice(mut self, views: Arc<ViewChoice>) -> Self {
        self.window_views = Some(views);
        self
    }

    /// Whether the window has a view choice at all; without one a component may offer its own switch.
    #[must_use]
    pub fn has_view_choice(&self) -> bool {
        self.window_views.is_some()
    }

    /// Whether this place shows what the window chose: the host gave a choice and the place fixes no view of its own.
    #[must_use]
    pub fn follows_window_view(&self) -> bool {
        self.window_views.is_some() && self.place_view().is_none()
    }

    /// The view choice of this place: the one of the window when the place follows it, else a [`ViewChoice::fixed`] one with the
    /// view of the place, or `contract_default` when the place names none.
    #[must_use]
    pub fn view_choice(&self, contract_default: &ViewName) -> Arc<ViewChoice> {
        let pinned = self.place_view();
        match (&self.window_views, pinned) {
            (Some(window), None) => Arc::clone(window),
            (_, pinned) => Arc::new(ViewChoice::fixed(
                pinned.unwrap_or_else(|| contract_default.clone()),
            )),
        }
    }

    /// The view the place fixes; a text that is no view word fixes nothing.
    fn place_view(&self) -> Option<ViewName> {
        let word = self.place.view.as_deref()?;
        ViewName::parse(word).ok()
    }

    /// The day of today (UTC) as days since 1970-01-01, from [`DrawCtx::clock`].
    #[must_use]
    pub fn today_days(&self) -> i64 {
        crate::today::days_of(self.clock.now())
    }
}

/// The sentence the host gave for `key` (`said`), or `name` when it answered with the key itself (it has no sentence):
/// the one rule "a sentence of the host, else the raw name" for every component that draws names from the data.
pub fn said_or(said: String, key: &str, name: &str) -> String {
    if said == key { name.to_owned() } else { said }
}

/// Pattern: Extension Interface (root) – a component that draws a form, named by its widget; the toolkit part (`BlincFormView` in
/// `fs-components-core`) makes the handle.
pub trait FormView: Send + Sync {
    /// The widget this view is: the key `widget` of its block in the contract (a test holds both lists equal).
    fn widget(&self) -> &'static str;
}

/// Pattern: Extension Interface (root) – the handle that keeps the state over a rebuild of the page; it holds no toolkit type.
/// The toolkit adds its own extension (`BlincMounted::build`) on top of it.
pub trait Mounted: Send + Sync {
    /// New rows after the module changed. A state the reader made (selection, search) stays where it still makes sense.
    fn refresh(&self, input: FormInput);

    /// A key the component may act on; `false` = not handled.
    fn key(&self, _key: crate::key::Key) -> bool {
        false
    }
}
