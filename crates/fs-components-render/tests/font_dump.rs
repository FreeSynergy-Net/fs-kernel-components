//! `FS_FONT_DUMP=1` prints what face the texts of a window are drawn in; without the variable nothing is written.
//!
//! One test body: the variable and the count of dumped builds are process wide.

use fs_components_render::{FONT_DUMP_VARIABLE, register_fonts, write_font_dump_if_enabled};

#[test]
fn the_dump_is_off_by_default_and_has_one_shape() {
    register_fonts();
    // SAFETY: the only test of this binary, no other thread reads the environment.
    unsafe { std::env::remove_var(FONT_DUMP_VARIABLE) };
    let mut quiet = Vec::new();
    assert_eq!(write_font_dump_if_enabled(&mut quiet), 0);
    assert!(quiet.is_empty(), "nothing is printed without the variable");

    unsafe { std::env::set_var(FONT_DUMP_VARIABLE, "1") };
    let mut frame_0 = Vec::new();
    // 2 kinds of text x 3 weights.
    assert_eq!(write_font_dump_if_enabled(&mut frame_0), 6);
    let mut after = Vec::new();
    assert_eq!(write_font_dump_if_enabled(&mut after), 6);
    let (frame_0, after) = (
        String::from_utf8(frame_0).unwrap(),
        String::from_utf8(after).unwrap(),
    );
    for line in frame_0.lines().chain(after.lines()) {
        assert!(line.starts_with("fs-font-dump moment="), "{line}");
        for key in [
            " text=",
            " weight=",
            " id=",
            " family=",
            " style=",
            " variation=",
            " generation=",
        ] {
            assert!(line.contains(key), "{key} missing in {line}");
        }
    }
    assert!(frame_0.lines().all(|l| l.contains("moment=frame0")));
    assert!(after.lines().all(|l| l.contains("moment=build2")));
    assert_eq!(
        frame_0
            .lines()
            .filter(|l| l.contains("text=family-text"))
            .count(),
        3
    );
    assert_eq!(
        frame_0
            .lines()
            .filter(|l| l.contains("text=generic-text"))
            .count(),
        3
    );
    // The same faces at frame 0 and after: the dump line differs in nothing but the moment.
    let strip = |s: &str| {
        s.lines()
            .map(|l| {
                l.replacen("moment=frame0", "moment=X", 1)
                    .replacen("moment=build2", "moment=X", 1)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(strip(&frame_0), strip(&after));
}
