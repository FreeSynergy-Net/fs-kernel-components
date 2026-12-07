//! Pattern: Value Object – what a program writes about one `scene` block: which object is the root, how deep, and which signal
//! becomes which command. Data only.
//!
//! ```toml
//! [scene]
//! kind = "Board"
//! root = "board-1"
//! depth = 2
//!
//! [[scene.on]]
//! signal = "scene.picked"
//! of = "Piece"
//! activity = "Update"
//! command = "piece.select"
//! ```
//! Other tables of the same file (menus, head-up display) belong to other components and are left alone.

use std::fmt;

use fs_kernel_scene_stage::OnSignal;
use serde::Deserialize;

/// One `scene` block of a form description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneDescription {
    /// Kind of the root object.
    pub kind: String,
    /// Identity of the root object.
    pub root: String,
    /// Levels below the root.
    pub depth: u32,
    /// Which signal becomes which command.
    pub on_signal: Vec<OnSignal>,
}

/// The description cannot be read; the text is the reader's, for the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescriptionError(pub String);

impl fmt::Display for DescriptionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "scene description: {}", self.0)
    }
}

impl std::error::Error for DescriptionError {}

#[derive(Deserialize)]
struct File {
    scene: Block,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Block {
    kind: String,
    root: String,
    #[serde(default)]
    depth: u32,
    #[serde(default)]
    on: Vec<Line>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    signal: String,
    of: String,
    activity: String,
    command: String,
}

impl SceneDescription {
    /// Read the table `scene` of a description.
    ///
    /// # Errors
    /// [`DescriptionError`] if the text is no TOML, has no table `scene`, or the table has an unknown or missing key.
    pub fn read(text: &str) -> Result<Self, DescriptionError> {
        let file: File = toml::from_str(text).map_err(|e| DescriptionError(e.to_string()))?;
        let block = file.scene;
        Ok(Self {
            kind: block.kind,
            root: block.root,
            depth: block.depth,
            on_signal: block
                .on
                .into_iter()
                .map(|line| OnSignal {
                    signal: line.signal,
                    of: line.of,
                    activity: line.activity,
                    command: line.command,
                })
                .collect(),
        })
    }
}
