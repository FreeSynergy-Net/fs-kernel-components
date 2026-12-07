//! Pattern: Composite – the element of the block: the picture, the labels above it, or the state that says why there is none.
//!
//! The picture goes to Blinc as raw bytes (`DrawContext::draw_rgba_pixels`): Blinc uploads them as they are into a texture
//! without an sRGB view and draws into its target without one, so the engine's sRGB bytes arrive unchanged (no second
//! encoding or decoding). Menus laid over this element stay above it.

use blinc_core::Rect;
use blinc_layout::canvas::canvas;
use blinc_layout::div::{Div, div};
use blinc_layout::text::text;
use fs_components_core::states::EmptyState;

use crate::Board;
use crate::board::State;

/// CSS of the block: only theme variables.
pub const STYLES: &str = r"
.fs-scene { overflow: hidden; }
.fs-scene-label { padding: 1px 6px; border-radius: var(--radius-default); background: var(--surface-elevated); color: var(--text-primary); font-size: var(--text-sm); }
";

/// The words of the block; this crate has none of its own.
#[derive(Clone, Debug, Default)]
pub struct SceneWords {
    /// While there is no picture yet.
    pub loading: String,
    /// When the scene cannot be shown.
    pub unavailable: String,
    /// The button that opens it again.
    pub retry: String,
}

/// The element of one `scene` block.
pub struct SceneView {
    id: String,
    board: Board,
    words: SceneWords,
}

impl SceneView {
    /// A view of `board`; element ids begin with `id`.
    pub fn new(id: &str, board: Board, words: SceneWords) -> Self {
        Self {
            id: id.to_owned(),
            board,
            words,
        }
    }

    /// The element, `width` x `height` logical pixels. The picture is stretched to that room.
    pub fn build(&self, width: f32, height: f32) -> Div {
        let root = div().id(&self.id).class("fs-scene").w(width).h(height);
        match self.board.state() {
            State::Running => self.running(root, width, height),
            State::Loading => root.child(EmptyState::new(&self.words.loading).id(&self.id).build()),
            State::Unavailable => {
                let board = self.board.clone();
                root.child(
                    EmptyState::new(&self.words.unavailable)
                        .id(&self.id)
                        .action(&self.words.retry, move || board.ask_retry())
                        .build(),
                )
            }
        }
    }

    #[allow(clippy::cast_precision_loss)] // picture sides are at most a few thousand pixels
    fn running(&self, root: Div, width: f32, height: f32) -> Div {
        let Some(picture) = self.board.picture() else {
            return root;
        };
        // Anchors are in pixels of the picture; the room may be another size (display scale, a resize not settled yet).
        let (sx, sy) = (width / picture.width as f32, height / picture.height as f32);
        let drawn = canvas(move |ctx, bounds| {
            ctx.draw_rgba_pixels(
                &picture.rgba,
                picture.width,
                picture.height,
                Rect::new(0.0, 0.0, bounds.width, bounds.height),
            );
        })
        .w(width)
        .h(height);
        self.board
            .labels()
            .into_iter()
            .fold(root.relative().child(drawn), |root, label| {
                root.child(
                    div()
                        .absolute()
                        .left(label.x * sx)
                        .top(label.y * sy)
                        .class("fs-scene-label")
                        .child(text(label.text).no_wrap()),
                )
            })
    }
}
