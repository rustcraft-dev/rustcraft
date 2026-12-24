//! The report of a bug (`/bug`): the server gathers its side in a folder of its game folder, and
//! names the folder to the player, whose game puts its own side under the same name
//! (`docs/how-to/rerun-a-game.md`). In a solo world, both are one folder.

use serde::{Deserialize, Serialize};

use crate::features::FeatureCodec;

/// The folder of the reports, in the game folder of a server and of a player.
pub const BUG_REPORTS_DIR: &str = "bug-reports";

/// The server kept its side of the report `name`, a plain folder name.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct BugKept {
    pub name: String,
}

impl FeatureCodec for BugKept {
    const FEATURE: &'static str = "rustcraft:core/bug";
}
