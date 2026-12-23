//! How a host gives a component its tile source.
//!
//! Pattern: Port + Null Object – [`TilePort`] is the one door through which a map component gets the source of its tiles (the
//! host reads the setting, opens the archive and hands over only the `TileSource`); [`NoTilePort`] is the host that has none.
//! The [`crate::drive::Drive`] that runs the source's futures is a port of its own, passed once beside it.

use std::sync::Arc;

use fs_tiles::TileSource;

/// Pattern: Port + Null Object - how a host gives a component its tile source.
pub trait TilePort: Send + Sync {
    /// The source of the tiles now, or `None` when the host has none (no setting, no file, an archive it refused). The
    /// component then says so; it never draws an empty area in silence.
    fn source(&self) -> Option<Arc<dyn TileSource>>;
}

/// The host without a tile source (Null Object): [`TilePort::source`] is always `None`.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoTilePort;

impl TilePort for NoTilePort {
    fn source(&self) -> Option<Arc<dyn TileSource>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use fs_components_styles::{StyleId, table_style};
    use fs_kernel_words::Locale;

    use super::{NoTilePort, TilePort};
    use crate::drive::Drive;
    use crate::form_read::FormInput;
    use crate::form_view::{DrawCtx, PlaceInfo};
    use crate::form_write::NoWrite;
    use crate::load_state::Load;

    fn input() -> FormInput {
        FormInput {
            form: String::new(),
            rows: Vec::new(),
            channels: Vec::new(),
            may: Vec::new(),
            load: Load::Ready,
            heads: None,
        }
    }

    fn ctx() -> DrawCtx {
        DrawCtx::new(
            PlaceInfo::default(),
            (
                table_style(StyleId::Simple).expect("Simple is a table style"),
                false,
            ),
            Arc::new(|k: &str| k.to_owned()),
            Locale::english(),
            Arc::new(NoWrite),
            Arc::new(input),
        )
    }

    struct Counting(std::sync::atomic::AtomicUsize);
    impl Drive for Counting {
        fn spawn(&self, _: std::pin::Pin<Box<dyn std::future::Future<Output = ()>>>) {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
    }

    #[test]
    fn the_port_without_a_source_has_none_and_is_the_default_of_a_context() {
        assert!(NoTilePort.source().is_none());
        assert!(ctx().tiles().source().is_none());
    }

    #[test]
    fn the_default_drive_runs_a_ready_future_and_the_given_one_replaces_it() {
        let ran = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = Arc::clone(&ran);
        ctx().drive().spawn(Box::pin(async move {
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
        }));
        assert!(
            ran.load(std::sync::atomic::Ordering::SeqCst),
            "run to its end"
        );
        let given = Arc::new(Counting(std::sync::atomic::AtomicUsize::new(0)));
        ctx()
            .with_drive(given.clone())
            .drive()
            .spawn(Box::pin(async {}));
        assert_eq!(given.0.load(std::sync::atomic::Ordering::SeqCst), 1);
    }
}
