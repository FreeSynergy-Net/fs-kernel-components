//! How a host gives a component its tile source.
//!
//! Pattern: Port + Null Object – [`TilePort`] is the one door through which a map component gets the source of its tiles (the
//! host reads the setting, opens the archive and hands over only the `TileSource`); [`NoTilePort`] is the host that has none.
//! The [`fs_components_form::drive::Drive`] that runs the source's futures is a port of its own, passed once beside it.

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
    use super::{NoTilePort, TilePort};

    #[test]
    fn the_port_without_a_source_has_none() {
        assert!(NoTilePort.source().is_none());
    }
}
