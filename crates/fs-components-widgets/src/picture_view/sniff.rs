//! Which bytes may become a picture on screen: png, jpeg and webp, found by looking at the BYTES.
//!
//! Pattern: Closed set in ONE place – the three formats are a fixed list ([`Format::of`] is the only `match` over them, a
//! fourth is a decision, not a growth); what the record CLAIMS (`media-type`) never builds the data address, it must only agree
//! with what the bytes are. The bytes are bounded before they are encoded or decoded (length first, then the pixels read from the
//! header), because the toolkit decodes at full size.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::limits::PictureLimits;
use super::reading::Shown;

/// The formats the block shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Png,
    Jpeg,
    Webp,
}

impl Format {
    /// What the bytes are, by their magic bytes; anything else (gif, svg, bmp, text …) is `None`.
    fn of(bytes: &[u8]) -> Option<(Self, image::ImageFormat)> {
        match image::guess_format(bytes).ok()? {
            image::ImageFormat::Png => Some((Self::Png, image::ImageFormat::Png)),
            image::ImageFormat::Jpeg => Some((Self::Jpeg, image::ImageFormat::Jpeg)),
            image::ImageFormat::WebP => Some((Self::Webp, image::ImageFormat::WebP)),
            _ => None,
        }
    }

    /// The media type of the format, as the data address names it.
    const fn media_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
        }
    }
}

/// Does the claimed media type (`image/PNG; x=y` counts as `image/png`) name this format?
fn agrees(claimed: &str, format: Format) -> bool {
    let main = claimed.split(';').next().unwrap_or_default().trim();
    main.eq_ignore_ascii_case(format.media_type())
}

/// What to show for `bytes` the record claims to be of `claimed`.
pub fn shown(bytes: &[u8], claimed: &str, limits: &PictureLimits) -> Shown {
    if u64::try_from(bytes.len()).map_or(true, |n| n > limits.max_bytes()) {
        return Shown::TooLarge;
    }
    let Some((format, decoder)) = Format::of(bytes) else {
        return Shown::Unreadable;
    };
    if !agrees(claimed, format) {
        return Shown::Unreadable;
    }
    let size =
        image::ImageReader::with_format(std::io::Cursor::new(bytes), decoder).into_dimensions();
    let Ok((width, height)) = size else {
        return Shown::Unreadable;
    };
    if width == 0 || height == 0 {
        return Shown::Unreadable;
    }
    if u64::from(width) * u64::from(height) > limits.max_pixels() {
        return Shown::TooLarge;
    }
    Shown::Picture(format!(
        "data:{};base64,{}",
        format.media_type(),
        STANDARD.encode(bytes)
    ))
}
