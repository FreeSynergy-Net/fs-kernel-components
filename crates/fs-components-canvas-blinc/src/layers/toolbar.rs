//! The toolbox: one button per tool and the zoom buttons.
//!
//! Pattern: View function – icons by freedesktop NAME through the icon lookup (never drawn here), the active tool marked with the
//! selected ground of the style; a press hands an `Action` to the host.

use std::sync::Arc;

use blinc_layout::div::{Div, div};
use fs_components_canvas::{Canvas, IconName};
use fs_components_core::icon::Tone;
use fs_components_core::icon_named::icon_named;
use fs_components_fields::Look;
use fs_types::contract_name::CheckedName;

use crate::action::Action;
use crate::look::DrawLook;
use crate::toolbar_look::ToolbarIcons;

fn button(
    icon: &IconName,
    active: bool,
    action: Action,
    look: &Look,
    press: &Arc<dyn Fn(Action) + Send + Sync>,
) -> Div {
    let palette = look.palette();
    let space = look.style.spacing;
    let press = Arc::clone(press);
    div()
        .p(space.xs)
        .rounded(look.style.radii.control)
        .bg(Look::color(if active {
            palette.selected
        } else {
            palette.panel
        }))
        .child(icon_named(
            icon.as_str(),
            look.style.icons.size,
            if active { Tone::Accent } else { Tone::Normal },
        ))
        .on_click(move |_| press(action.clone()))
}

/// The toolbar of `canvas` (the caller places it).
pub(crate) fn toolbar(
    canvas: &Canvas,
    icons: &ToolbarIcons,
    look: &Look,
    draw: &DrawLook,
    press: &Arc<dyn Fn(Action) + Send + Sync>,
) -> Div {
    let palette = look.palette();
    let space = look.style.spacing;
    let active = canvas.toolbox().active().map(|tool| tool.name().clone());
    let mut row = div()
        .flex_row()
        .gap(space.xs)
        .p(space.xs)
        .rounded(look.style.radii.card)
        .bg(Look::color(palette.panel))
        .border(draw.border(false), Look::color(palette.border));
    for tool in canvas.toolbox().identities() {
        let on = active.as_ref() == Some(tool.name());
        row = row.child(button(
            tool.icon(),
            on,
            Action::Use(tool.name().clone()),
            look,
            press,
        ));
    }
    row.child(button(icons.zoom_in(), false, Action::ZoomIn, look, press))
        .child(button(
            icons.zoom_out(),
            false,
            Action::ZoomOut,
            look,
            press,
        ))
        .child(button(icons.fit(), false, Action::Fit, look, press))
}
