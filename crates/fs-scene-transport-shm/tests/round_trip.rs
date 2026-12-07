//! The whole way without a GPU: create, share, release, adopt, write, read; and what is refused.
//! One test function, so no other test reuses a descriptor number while this one looks at it.

use fs_scene_transport_shm::{Block, Handle, Rows, SUPPORTED, View};

#[test]
fn create_share_adopt_write_read_and_refusals() {
    assert_eq!(
        Rows::checked(4, 2, 16, 32).map(|r| (r.row, r.size)),
        Some((16, 32))
    );
    for (width, height, stride, size) in [
        (4, 2, 8, 16),
        (4, 2, 16, 31),
        (0, 2, 16, 32),
        (4, 2, u64::MAX, 32),
        (4, u32::MAX, 1 << 40, 32),
    ] {
        assert_eq!(Rows::checked(width, height, stride, size), None);
    }
    if !SUPPORTED {
        return;
    }
    let mut block = Block::new(32).expect("block");
    let number = block.share().expect("share").release();
    // SAFETY: released just above, taken once.
    let handle = unsafe { Handle::adopt(number) }.expect("a handle");
    let view = View::open(handle, 32).expect("view");
    assert!(!block.write(&[1; 31]), "wrong length");
    assert!(block.write(&[7; 32]));
    assert_eq!(view.bytes(), [7; 32]);
    assert!(
        View::open(block.share().expect("share"), 33_000).is_err(),
        "too small"
    );
    // SAFETY: neither number is a handle, so nothing is taken over.
    assert!(unsafe { Handle::adopt(0) }.is_none() && unsafe { Handle::adopt(-1) }.is_none());

    #[cfg(target_os = "linux")]
    {
        use std::os::fd::IntoRawFd;
        let path = format!("/proc/self/fd/{}", block.share().expect("share").release());
        assert!(std::fs::read_link(&path).is_ok());
        let open_rw = std::fs::OpenOptions::new().write(true).open(&path);
        let writable = open_rw.and_then(|f| {
            // SAFETY: a mapping that is expected to fail and is never used.
            unsafe { memmap2::MmapMut::map_mut(&f) }
        });
        assert!(writable.is_err(), "a receiver cannot map for writing");

        let flags = rustix::fs::MemfdFlags::CLOEXEC;
        let unsealed = std::fs::File::from(rustix::fs::memfd_create("open", flags).expect("memfd"));
        unsealed.set_len(32).expect("length");
        // SAFETY: given up here, taken once.
        let handle = unsafe { Handle::adopt(i64::from(unsealed.into_raw_fd())) }.expect("handle");
        assert!(View::open(handle, 32).is_err(), "not sealed");

        let number = block.share().expect("share").release();
        let path = format!("/proc/self/fd/{number}");
        // SAFETY: released just above, taken once.
        drop(unsafe { Handle::adopt(number) });
        assert!(std::fs::read_link(&path).is_err(), "closed on drop");
    }
}
