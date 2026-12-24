//! Tokens that the theme contract names beyond the set Blinc's theme has: `--control-border` (the edge of a box a person ticks),
//! `--code-bg` (the ground of a code block), `--control-hover-bg` and `--control-pressed-bg` (the ground of a button under the
//! pointer and while it is held down), the four grounds of the board (`--board-column-bg`, `--board-lane-bg`, `--board-lane-head-bg`,
//! `--board-lane-frame`: a column, a lane, the head of a lane and the frame of both; each a share of the text colour over the surface, so
//! the board has drawn areas in light and in dark and a style may set its own), and the three grounds of a card (`--card-held-bg`, `--card-hover-bg`, `--card-slot-bg`: a held card, a card under
//! the pointer and the empty place a carried card left; always opaque, never the 6 percent wash of `--accent-subtle`), and the ten tokens of the clock (`--fs-clock-*`: face, ticks, hands, night shade, digits, two line widths; the clock looks read them, never numbers in code).
//! the three tokens of a button (`--button-padding-block`, `--button-padding-inline`, `--button-label-size`: the space around the label and the label size; a style may set smaller or larger values, the sheet keeps a minimum height of 24 px that no token lowers).
//! Plain CSS text over the theme variables, so a token follows the scheme of the theme (light, dark) without a second table.
//!
//! Pattern: none (constants). The shares are measured: the tests of `fs-components-workbenches` (`wiki_tokens*.rs`) draw the
//! pictures and demand 3:1 for the control edge (WCAG 2.1, 1.4.11) and a visible step for the code ground.

/// The tokens for every style: the edge of an empty box is half text colour over the ground it stands on (3:1 or more in light
/// and in dark), the code ground is a faint wash of the text colour over the surface (the hover ground, `--accent-subtle`,
/// is the same wash of 6 percent, so a code block must not take that one: it would vanish when its row is hovered). That
/// 6 percent wash is too faint to show which button the pointer is on, so buttons take their own two grounds: 12 percent of
/// the text colour under the pointer, 24 percent while held down.
pub const TOKENS: &str = r"
:root {
    --control-border: color-mix(in srgb, var(--text-primary) 55%, var(--surface));
    --code-bg: color-mix(in srgb, var(--text-primary) 5%, var(--surface));
    --control-hover-bg: color-mix(in srgb, var(--text-primary) 12%, var(--surface));
    --control-pressed-bg: color-mix(in srgb, var(--text-primary) 24%, var(--surface));
    --board-column-bg: color-mix(in srgb, var(--text-primary) 4%, var(--surface));
    --board-lane-bg: color-mix(in srgb, var(--text-primary) 7%, var(--surface));
    --board-lane-head-bg: color-mix(in srgb, var(--text-primary) 14%, var(--surface));
    --board-lane-frame: color-mix(in srgb, var(--text-primary) 40%, var(--surface));
    --card-held-bg: color-mix(in srgb, var(--primary) 14%, var(--surface-elevated));
    --card-hover-bg: color-mix(in srgb, var(--primary) 8%, var(--surface-elevated));
    --card-slot-bg: color-mix(in srgb, var(--text-primary) 8%, var(--surface));
    --fs-clock-face: var(--surface);
    --fs-clock-tick: color-mix(in srgb, var(--text-primary) 55%, var(--surface));
    --fs-clock-tick-major: var(--text-primary);
    --fs-clock-hand-hour: var(--text-primary);
    --fs-clock-hand-minute: var(--text-primary);
    --fs-clock-hand-second: var(--primary);
    --fs-clock-night: color-mix(in srgb, var(--text-primary) 14%, var(--surface));
    --fs-clock-digits: var(--text-primary);
    --fs-clock-tick-width: 1px;
    --fs-clock-hand-width: 3px;
    --fs-focus-width: 2px;
    --fs-focus-offset: 2px;
    --button-padding-block: 4px;
    --button-padding-inline: 10px;
    --button-label-size: 11px;
}
.cn-checkbox { border-color: var(--control-border); }
.cn-checkbox:hover:not(:checked) { border-color: var(--text-primary); }
";

/// The names of the variables of [`TOKENS`] (without the leading `--`).
pub const NAMES: [&str; 26] = [
    "control-border",
    "code-bg",
    "control-hover-bg",
    "control-pressed-bg",
    "board-column-bg",
    "board-lane-bg",
    "board-lane-head-bg",
    "board-lane-frame",
    "card-held-bg",
    "card-hover-bg",
    "card-slot-bg",
    "fs-clock-face",
    "fs-clock-tick",
    "fs-clock-tick-major",
    "fs-clock-hand-hour",
    "fs-clock-hand-minute",
    "fs-clock-hand-second",
    "fs-clock-night",
    "fs-clock-digits",
    "fs-clock-tick-width",
    "fs-clock-hand-width",
    "fs-focus-width",
    "fs-focus-offset",
    "button-padding-block",
    "button-padding-inline",
    "button-label-size",
];

/// Craft is dark with a ground of almost the same grey as the panel: the code ground needs more of the text colour to stand off.
pub const CRAFT_TOKENS: &str = r"
:root {
    --code-bg: color-mix(in srgb, var(--text-primary) 12%, var(--surface));
}
";
