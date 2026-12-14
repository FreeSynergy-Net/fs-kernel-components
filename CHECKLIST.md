# Open work – fs-kernel-components

These are the open items for this repo, moved here from the program checklist.

- [ ] Dock frame and dock area (oxui-dock 0.6.0 without ui) with tab/split/close/focus layout; measure build time and Windows first, stop if foreign weight is too large.
- [ ] Add a list block for the cards-in-columns form, so the two-window picture shows board and list.
- [ ] Theme fallback per block: coverage check and theme lookup in Rust, scoped sheet measurement, theme-fallback line, and the history setting.
- [ ] Calendar grid review items: week-cell text check, duplicated row sizing, public type hardening, column width as theme token. The settings suite formatting item belongs to the settings crate.
- [ ] Settings access button at the app bar end, four screen checks, owner parameter for answers, settings grouped by owner, old settings command path cleaned up.
- [ ] Context accessors for settings wait for the 0.6.0 pin lift and a security review in the bundle.
- [ ] Table and split give the list half the window; narrow columns break words; the split divider is drawn as a thick bar.
- [ ] Reset confirm button says "Delete": the confirm dialog needs its own word through an additive contract change, plus a shared reset text.
- [ ] Narrow columns wrap per letter in dialogs: the form has no width rule; the column fit needs a minimum width as data plus a visual proof.
- [ ] Look follows the setting live: `AppWidget`-side `follow_look` (StyleFollows on `Settings::observe`) is in `unreviewed/look-scheme-fs-kernel-components`; needs the window proof (a pixel pair per style in a real window) and the release before the starter can pin it.
