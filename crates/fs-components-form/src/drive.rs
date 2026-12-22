//! The port through which a component hands work that waits (a tile, a download) to its host.
//!
//! Pattern: Port (hexagonal) – a component never blocks and never starts a thread of its own for such work; it gives
//! the future to the host, and the host runs it where it likes (a runtime, the event loop of a browser, a test).

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Waker};

/// Pattern: Port – the host that runs the futures a component hands over.
///
/// The future has no `Send` bound on purpose: the host spawns it locally (one thread, as on `wasm32`), so a source that
/// holds something thread-bound can be used. The handle itself is shared between threads, as every surface is.
pub trait Drive: Send + Sync {
    /// Run `future` to its end, now or later. A future that is dropped without its end is not an error: the component
    /// has given up its place and does not need the answer any more.
    fn spawn(&self, future: Pin<Box<dyn Future<Output = ()>>>);
}

/// Pattern: Null Object (default host) – runs a future to its end on the calling thread, at once.
///
/// This is what a [`crate::form_view::DrawCtx`] has until the host gives a better [`Drive`]: the future is polled with a
/// waker that does nothing, and the thread yields between polls until the future is ready, so a tile never stays loading
/// for ever because nobody ran it. It blocks the caller for as long as the future waits: a source that answers at once
/// (a file, memory) is fine, a source that waits for a network needs a real host drive.
#[derive(Clone, Copy, Debug, Default)]
pub struct InlineDrive;

impl Drive for InlineDrive {
    fn spawn(&self, mut future: Pin<Box<dyn Future<Output = ()>>>) {
        let mut context = Context::from_waker(Waker::noop());
        while future.as_mut().poll(&mut context).is_pending() {
            std::thread::yield_now();
        }
    }
}
