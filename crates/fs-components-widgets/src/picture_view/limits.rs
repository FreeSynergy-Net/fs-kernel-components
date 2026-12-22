//! What the block accepts of a picture, read from data.
//!
//! Pattern: Value Object with a security floor – the two numbers the block obeys (bytes, pixels) ship as data
//! (`data/picture-limits.toml`); the code holds a CEILING no data may raise (stricter yes, weaker never).

use std::sync::OnceLock;

/// The most bytes any data may allow (a floor of security: a larger value of the file is cut down to it).
pub const CEILING_BYTES: u64 = 64 * 1024 * 1024;
/// The most pixels any data may allow (width x height; the decoder holds four bytes per pixel).
pub const CEILING_PIXELS: u64 = 100_000_000;

/// The shipped default.
const SHIPPED: &str = include_str!("../../data/picture-limits.toml");

/// What one picture may be at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PictureLimits {
    max_bytes: u64,
    max_pixels: u64,
}

impl PictureLimits {
    /// The default, from `data/picture-limits.toml`.
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped file is valid.
    #[must_use]
    pub fn standard() -> Self {
        static STANDARD: OnceLock<PictureLimits> = OnceLock::new();
        *STANDARD.get_or_init(|| Self::parse(SHIPPED).expect("data/picture-limits.toml is valid"))
    }

    /// Limits from the text of a data file; a value above the ceiling is cut down to it.
    ///
    /// # Errors
    /// The name of the key that is missing, is no whole number, or is 0.
    pub fn parse(text: &str) -> Result<Self, String> {
        let table: toml::Table = text.parse().map_err(|e| format!("not TOML: {e}"))?;
        let number = |key: &str| {
            table
                .get("picture")
                .and_then(|p| p.get(key))
                .and_then(toml::Value::as_integer)
                .and_then(|n| u64::try_from(n).ok())
                .filter(|n| *n > 0)
                .ok_or_else(|| format!("picture.{key} must be a whole number above 0"))
        };
        Ok(Self {
            max_bytes: number("max_bytes")?.min(CEILING_BYTES),
            max_pixels: number("max_pixels")?.min(CEILING_PIXELS),
        })
    }

    /// The most bytes.
    #[must_use]
    pub const fn max_bytes(&self) -> u64 {
        self.max_bytes
    }

    /// The most pixels.
    #[must_use]
    pub const fn max_pixels(&self) -> u64 {
        self.max_pixels
    }
}
