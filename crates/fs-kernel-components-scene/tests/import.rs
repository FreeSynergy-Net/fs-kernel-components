//! The importing half believes nothing unchecked (the block's own refusals are tested in `fs-scene-transport-shm`).

use fs_kernel_components_scene::{BlincFrameSink, Board};
use fs_kernel_scene_frame::{
    BufferTicket, FrameError, FrameSink, FrameSize, FrameSpec, PixelFormat, RawOsHandle, SwapSet,
    TransportId,
};
use fs_scene_transport_shm::{Block, SUPPORTED};

fn set(stride: u64, size: u64, block: usize) -> SwapSet {
    let mut ticket = BufferTicket::default()
        .with("stride", stride)
        .with("size", size);
    let block = Block::new(block).expect("block");
    let handle = block.share().expect("share").release();
    ticket.handles.push(RawOsHandle(handle));
    SwapSet {
        transport: TransportId::new("cpu-shared"),
        spec: FrameSpec {
            size: FrameSize {
                width: 4,
                height: 4,
            },
            format: PixelFormat::Rgba8UnormSrgb,
            scale_milli: 1000,
            alpha: false,
        },
        buffers: vec![ticket],
    }
}

#[test]
fn bad_tickets_are_refused_and_a_good_one_is_taken() {
    if !SUPPORTED {
        return;
    }
    let mut sink = BlincFrameSink::new(Board::default());
    assert_eq!(sink.imports()[0].id.0, "cpu-shared");
    for (what, bad) in [
        ("stride under a row", set(8, 32, 64)),
        ("size under the rows", set(16, 32, 64)),
        ("block under the size", set(16_384, 65_536, 4_096)),
        ("absurd size", set(16, u64::MAX, 64)),
    ] {
        assert!(
            matches!(sink.attach(bad), Err(FrameError::Unsupported { .. })),
            "{what}"
        );
    }
    sink.attach(set(16, 64, 64)).expect("a good set");
}
