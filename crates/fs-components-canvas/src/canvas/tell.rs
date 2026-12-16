//! Carrying out a command.
//!
//! Pattern: Command handler – the ONE `match` over the closed set of payloads. What the canvas owns itself (selection, view)
//! it does; what the owner of the items decides, it asks the [`crate::Binding`] first and shows the answer: a refused order
//! leaves the model unchanged.

use fs_components_form::capability::{Done, Edge, Told, Viewport};
use fs_components_form::state::Reason;
use fs_kernel_decision::Ruling;

use super::Canvas;
use crate::{CanvasCommand, Payload, Target};

fn missing() -> Told {
    Ruling::No(Reason::refused(404, "no-such-item"))
}

impl Canvas {
    /// Carry out `command`. `Yes` = done, `No` = refused (nothing changed), `NotYet` = under way (nothing changed yet).
    pub fn order(&self, command: &CanvasCommand) -> Told {
        match command.payload() {
            Payload::Pick(targets) => {
                if targets.iter().all(|target| self.knows(target)) {
                    self.chosen.replace(targets.clone())
                } else {
                    missing()
                }
            }
            Payload::Within(inside) => self.chosen.replace(
                self.items
                    .within(inside)
                    .into_iter()
                    .map(Target::Item)
                    .collect(),
            ),
            Payload::Pan(by) => self.pan(*by),
            Payload::About(target) if !self.knows(target) => missing(),
            Payload::Order { item, .. } if self.items.placement(item).is_none() => missing(),
            Payload::Connector { edge, .. } if !self.edges.all().contains(edge) => missing(),
            Payload::Frame(frame) if !self.declares(frame) => {
                Ruling::No(Reason::refused(404, "no-such-kind"))
            }
            Payload::Note(_)
            | Payload::Frame(_)
            | Payload::Order { .. }
            | Payload::Connector { .. }
            | Payload::About(_) => self.asked(command),
            Payload::Move { items, by } => self.moved(command, items, *by),
            Payload::Resize { item, by } => self.resized(command, item, *by),
            Payload::Connect { from, to, ends } => self.connected(command, from, to, *ends),
        }
    }

    /// Whether the owner declares the kind of `frame`.
    fn declares(&self, frame: &crate::Frame) -> bool {
        self.binding
            .frame_kinds()
            .iter()
            .any(|decl| decl.kind() == frame.kind())
    }

    /// Whether the canvas has this target.
    fn knows(&self, target: &Target) -> bool {
        match target {
            Target::Item(item) => self.items.placement(item).is_some(),
            Target::Connector(edge) => self.edges.all().contains(edge),
        }
    }

    /// The owner decides; the canvas may be written first.
    fn asked(&self, command: &CanvasCommand) -> Told {
        let writable = self.states.writable();
        if !matches!(writable, Ruling::Yes(_)) {
            return writable;
        }
        self.binding.send(command)
    }

    fn moved(
        &self,
        command: &CanvasCommand,
        items: &[fs_components_form::component::ItemKey],
        by: fs_components_form::view2d::Offset,
    ) -> Told {
        let places: Option<Vec<_>> = items
            .iter()
            .map(|item| self.items.placement(item).map(|p| (item, p.moved(by))))
            .collect();
        let Some(places) = places else {
            return missing();
        };
        let told = self.asked(command);
        if matches!(told, Ruling::Yes(_)) {
            for (item, place) in places {
                let _told = self.items.place(item, place);
            }
        }
        told
    }

    fn resized(
        &self,
        command: &CanvasCommand,
        item: &fs_components_form::component::ItemKey,
        by: fs_components_form::view2d::Offset,
    ) -> Told {
        let Some(place) = self.items.placement(item) else {
            return missing();
        };
        let Some(next) = place.resized(by) else {
            return Ruling::No(Reason::refused(409, "no-size"));
        };
        let told = self.asked(command);
        if matches!(told, Ruling::Yes(_)) {
            let _told = self.items.place(item, next);
        }
        told
    }

    /// The edge is linked first (a cycle is refused there, nothing is asked), then the owner is asked; a refusal takes the
    /// edge away again.
    fn connected(
        &self,
        command: &CanvasCommand,
        from: &fs_components_form::component::ItemKey,
        to: &fs_components_form::component::ItemKey,
        ends: crate::Ends,
    ) -> Told {
        if self.items.placement(from).is_none() || self.items.placement(to).is_none() {
            return missing();
        }
        let writable = self.states.writable();
        if !matches!(writable, Ruling::Yes(_)) {
            return writable;
        }
        let edge = Edge {
            from: from.clone(),
            to: to.clone(),
            kind: self.limits.kind().clone(),
        };
        let linked = self.edges.link(&edge);
        if !matches!(linked, Ruling::Yes(Done::Changed)) {
            return linked;
        }
        let told = self.binding.send(command);
        if matches!(told, Ruling::Yes(_)) {
            self.anchored.remember(&edge, ends);
        } else {
            let _told = self.edges.unlink(&edge);
        }
        told
    }
}
