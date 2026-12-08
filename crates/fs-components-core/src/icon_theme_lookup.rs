//! An icon theme folder answers for an icon name.
//!
//! Pattern: Adapter — the existing lookup of the Icon Theme Specification ([`IconTheme::lookup`], a path) behind the port
//! [`Icons`] (a picture or a gap).

use std::path::Path;

use fs_components_styles::{
    FoundIcon, IconLookup, IconName, IconPicture, IconSize, Icons, MissingIcon, Png, Svg,
};

use crate::icon_theme::IconTheme;

/// The picture of the file; a file that cannot be read or is not what its ending says is no icon.
fn read(path: &Path) -> Option<IconPicture> {
    if path.extension()? == "svg" {
        Svg::new(&std::fs::read_to_string(path).ok()?).map(IconPicture::Vector)
    } else {
        Png::new(std::fs::read(path).ok()?).map(IconPicture::Raster)
    }
}

impl Icons for IconTheme {
    fn icon(&self, name: IconName, size: IconSize) -> IconLookup {
        self.lookup(name.as_str(), size.get())
            .and_then(|path| {
                let answered = IconName::parse(path.file_stem()?.to_str()?).ok()?;
                Some(FoundIcon::new(name, answered, read(&path)?))
            })
            .map_or_else(
                || IconLookup::Missing(MissingIcon::new(name)),
                IconLookup::Found,
            )
    }
}
