//! `picture-view`: only png, jpeg and webp, bounded in bytes and pixels, the data address built from what the BYTES are.
//!
//! Mutants (each must turn a test red):
//! - the byte length is not bounded                                       -> `bytes_over_the_limit_are_too_large`
//! - the limit is `>=` instead of `>` (the exact size is refused)         -> `bytes_over_the_limit_are_too_large`
//! - the pixels (width x height of the header) are not bounded            -> `a_header_that_claims_huge_pixels_is_too_large`
//! - gif, svg or bmp are let through (any format of the decoder)          -> `only_png_jpeg_and_webp_are_shown`
//! - the data address names the claimed media type, not the sniffed one   -> `the_address_names_what_the_bytes_are`
//! - a claimed type that disagrees with the bytes is let through          -> `a_claim_that_disagrees_with_the_bytes_is_refused`
//! - the ceiling of the code is not applied to the data                   -> `data_cannot_raise_the_limits_above_the_ceiling`

mod common;
mod picture_support;

use std::sync::Arc;

use fs_components_core::contents::ContentOutcome;
use fs_components_widgets::picture_view::{
    CEILING_BYTES, CEILING_PIXELS, PictureLimits, Reading, Shown,
};
use fs_components_words::Locale;
use picture_support::formats::{bmp, gif, jpeg, png_claiming, svg, webp};
use picture_support::{KNOWN, ctx, host_saying, input, png};

fn limits(bytes: u64, pixels: u64) -> PictureLimits {
    PictureLimits::parse(&format!(
        "[picture]\nmax_bytes = {bytes}\nmax_pixels = {pixels}\n"
    ))
    .expect("limits")
}

fn shown(bytes: Vec<u8>, claimed: &str, limits: &PictureLimits) -> Shown {
    let h = host_saying(ContentOutcome::Bytes(bytes));
    let data = input(&[("label", "x"), ("media", KNOWN), ("media-type", claimed)]);
    Reading::within(&data, &ctx(&Arc::clone(&h), Locale::english()), limits).shown
}

fn standard(bytes: Vec<u8>, claimed: &str) -> Shown {
    shown(bytes, claimed, &PictureLimits::standard())
}

#[test]
fn bytes_over_the_limit_are_too_large() {
    let bytes = png();
    let size = bytes.len() as u64;
    assert_eq!(
        shown(bytes.clone(), "image/png", &limits(size - 1, 1000)),
        Shown::TooLarge
    );
    assert!(
        matches!(
            shown(bytes, "image/png", &limits(size, 1000)),
            Shown::Picture(_)
        ),
        "the exact size is allowed"
    );
}

#[test]
fn a_header_that_claims_huge_pixels_is_too_large() {
    let tiny = png_claiming(20_000, 20_000);
    assert!(tiny.len() < 100, "a few bytes only");
    assert_eq!(standard(tiny, "image/png"), Shown::TooLarge);
    assert_eq!(
        shown(png(), "image/png", &limits(1 << 20, 7)),
        Shown::TooLarge,
        "4 x 2 = 8 pixels pass 7"
    );
}

#[test]
fn only_png_jpeg_and_webp_are_shown() {
    for (bytes, claimed) in [
        (gif(), "image/gif"),
        (svg(), "image/svg+xml"),
        (bmp(), "image/bmp"),
    ] {
        assert_eq!(
            standard(bytes.clone(), claimed),
            Shown::Unreadable,
            "{claimed}"
        );
        // dressed up as a png: the claim fits no more than the bytes do
        assert_eq!(
            standard(bytes, "image/png"),
            Shown::Unreadable,
            "{claimed} claimed as png"
        );
    }
    for (bytes, claimed) in [
        (png(), "image/png"),
        (jpeg(), "image/jpeg"),
        (webp(), "image/webp"),
    ] {
        assert!(
            matches!(standard(bytes, claimed), Shown::Picture(_)),
            "{claimed}"
        );
    }
}

#[test]
fn the_address_names_what_the_bytes_are() {
    let Shown::Picture(uri) = standard(png(), "Image/PNG; charset=binary") else {
        panic!("a picture")
    };
    assert!(uri.starts_with("data:image/png;base64,"), "{uri}");
    let Shown::Picture(uri) = standard(jpeg(), "image/jpeg") else {
        panic!("a picture")
    };
    assert!(uri.starts_with("data:image/jpeg;base64,"), "{uri}");
    let Shown::Picture(uri) = standard(webp(), "image/webp") else {
        panic!("a picture")
    };
    assert!(uri.starts_with("data:image/webp;base64,"), "{uri}");
}

#[test]
fn a_claim_that_disagrees_with_the_bytes_is_refused() {
    assert_eq!(
        standard(jpeg(), "image/png"),
        Shown::Unreadable,
        "claimed png, bytes are jpeg"
    );
    assert_eq!(
        standard(b"just some text".to_vec(), "image/png"),
        Shown::Unreadable
    );
    assert_eq!(standard(png(), "text/plain"), Shown::Unreadable);
    assert_eq!(standard(png(), ""), Shown::Unreadable);
}

#[test]
fn data_cannot_raise_the_limits_above_the_ceiling() {
    let raised = limits(u64::MAX / 2, u64::MAX / 2);
    assert_eq!(raised.max_bytes(), CEILING_BYTES);
    assert_eq!(raised.max_pixels(), CEILING_PIXELS);
    let shipped = PictureLimits::standard();
    assert!(shipped.max_bytes() <= CEILING_BYTES && shipped.max_pixels() <= CEILING_PIXELS);
    assert!(PictureLimits::parse("[picture]\nmax_bytes = 0\nmax_pixels = 5\n").is_err());
    assert!(PictureLimits::parse("[picture]\nmax_bytes = 5\n").is_err());
}
