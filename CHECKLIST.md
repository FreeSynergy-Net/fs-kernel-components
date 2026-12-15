# Open work – fs-kernel-components

These are the open items for this repo, moved here from the program checklist.

- [ ] Dock frame and dock area (oxui-dock 0.6.0 without ui) with tab/split/close/focus layout; measure build time and Windows first, stop if foreign weight is too large.
- [ ] Add a list block for the cards-in-columns form, so the two-window picture shows board and list.
- [ ] Theme fallback per block: coverage check and theme lookup in Rust, scoped sheet measurement, theme-fallback line, and the history setting.
- [ ] Calendar grid review items: week-cell text check, duplicated row sizing, public type hardening, column width as theme token. The settings suite formatting item belongs to the settings crate.
- [ ] Settings access button at the app bar end, four screen checks, owner parameter for answers, settings grouped by owner, old settings command path cleaned up.
- [ ] Context accessors for settings wait for the 0.6.0 pin lift and a security review in the bundle.
- [ ] 14.12. Code editor (Blinc 3.5): the editor behind `source_editor` now builds only the rows near its view, so a very long text should open without a pause; add a picture or timing test with a text of many thousand lines and check that scroll, selection and the minimap still work.
- [ ] 14.12. Canvas drawings (Blinc 3.5): canvases that draw a gradient or sit under a moving node stay on the fast row path; use the canvas for the planned canvas component, the draw component and the node editor (viewports in the compositor draw in the right order), and re-measure the chart and map canvases on a big data set.
- [ ] Table and split give the list half the window; narrow columns break words; the split divider is drawn as a thick bar.
- [ ] Reset confirm button says "Delete": the confirm dialog needs its own word through an additive contract change, plus a shared reset text.
- [ ] Narrow columns wrap per letter in dialogs: the form has no width rule; the column fit needs a minimum width as data plus a visual proof.
- [ ] Look follows the setting live: `AppWidget`-side `follow_look` (StyleFollows on `Settings::observe`) is in `unreviewed/look-scheme-fs-kernel-components`; needs the window proof (a pixel pair per style in a real window) and the release before the starter can pin it.
- [ ] 14.12. Look (bundle review b9/3d): Craft is forced dark by `StyleFollows::set_style` but not in the forms picture path (`--color-scheme light` draws Craft light): settle which is right and make both paths agree (K3: look_pictures vs look_live)
- [ ] The test of `common.not-set-up-yet` (`crates/fs-components-words/tests/common_set.rs`) uses the literal words; at the next `fs-interfaces` pin (0.6.17 or later) assert against `Notice::not_set_up_yet().text()` instead (define once).
- [ ] 14.12. Look K2 (C1's repaint card): `LookFollow` refreshes on a background thread, so `set_style` changes the process-wide theme OFF the UI thread and nothing asks for a redraw: `StyleFollows::apply` now requests a rebuild after `set_style` (done 14.12.); still open: hand the change to the UI thread (event-loop proxy), which Blinc does not expose to us; proof of a live repaint in a RUNNING installed window (settings program -> service -> window) is still open (owner C1, after the publish)
- [ ] 14.12. Look N2: going back to "system" means removing the value `fs.look.scheme`; the settings form must offer a reset
- [x] 14.12. Changelog text: name the AI help in an English bullet too (0.7.1 names it only in the German line) (done 14.12.)
- [ ] 14.12. Look proof: the picture test `look_pictures` of fs-kernel-forms 0.8.0 runs nowhere (no graphics adapter locally or in CI), so the pixel proof per style and scheme is unproven until a machine with an adapter runs it; the token test `look_live` covers the resolved tokens only
- [ ] N1 follow-up: the host passes the reader's locale to `Say::number_format()` (today it defaults to English for a `Say` that does not override it, for example the closure `Say` of the app); a person's own number-format override later is a settings-profile entry on top of the CLDR symbols.
- [ ] 15.12. LR-2 starter card: delete the starter catalog's own copy of `fs.look.font` (declared here now with its reader); repo fs-starter, not edited from this repo.
- [ ] 15.12. LR-2 the choices of `fs.look.font` are a fixed list (`data/fonts.toml`, five families of open licence); offer the fonts that are really installed instead (needs a `fonts:installed` choice source of `ShellSettings`, fed from the system font database, and a way to turn a family name into a choice word) and let fs-software's `kind = font` packages add choices. Also: only the sans family follows; Craft's mono face (`styles::craft::MONO`) and the emoji font are not part of the choice.
- [ ] 15.12. LR-2 a missing family is said once on stderr (the render crate has no other log path); route it to the shell's notice/log once the app has one.
