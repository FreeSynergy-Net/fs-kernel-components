# fs-components-actions - Design

The action buttons of a record or a kind as a pure model (no Blinc, no module crate). CUT-object-layer §5: the resolved kind answers `offers()`; the component shows the words and starts the bound workflow; settings choose the variant (direct, confirmed, step by step, approved by another person) as DATA, because the offer already carries the chosen workflow name.

## Pattern map

| Where | Pattern | Why |
|---|---|---|
| `bar.rs` `ActionBar` | Result Object | built once from `Offers`; drawn from; `press(word, starter)` |
| `button.rs` `ActionButton`, `ButtonState` | Value Object | word, label (shared text), icon name, free (workflow) or disabled (reason name) |
| `words.rs` `ActionWords` | Registry over data | `data/action-words.toml`: word -> shared label `common.*`, freedesktop icon; order = button order |
| `starter.rs` `ActionStarter` | Strategy (port) | ASYNC (boxed local future); the host wires it to `fs-workflow-run` and its runtime drives it; `Done` / `Refused(door's reason)` / `Waiting` (only a pause for a person) |
| `bar.rs` pending mark | State | open from the start to the end (or drop) of a run; a second press starts nothing |
| `icon.rs` `IconName` | Value Object | parse, don't validate |

Port 1 (offers) is `OffersSource` of `fs-kernel-interfaces`, used directly. Port 2 is `ActionStarter`. Drawing: `fs-components-widgets` `toolbar::actions` (`items`, `ActionRow`) over the one `Toolbar`; the toolbar shows labels and reasons (tooltip) and has no icon slot yet, the icon NAME is in the bar for the day it has.

## Rules kept

* An absent word is not in `Offers`, so never drawn. A locked word is drawn disabled with its reason; a press does nothing and the starter is not called.
* No command name in the component: keys are words of the offer, the press hands over the workflow name of the offer. The door decides again at invoke; an offer is never a permission.
* A word without a row in the words file is not drawn and is listed by `ActionBar::unlabelled` (a row is one line of data).
* One start per press: while a run is pending, `press` answers `None` without calling the starter. `Waiting` is never "busy"; busy is the pending state. A refusal shows the DOOR's reason: an offer is never a permission.
