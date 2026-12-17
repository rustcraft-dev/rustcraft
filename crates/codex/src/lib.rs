//! What the Codex, the game's own wiki, and the wiki (rustcraft.dev/wiki) show besides the tables of the
//! game: the markup of their texts. The texts themselves are in `assets/lang` (`codex.*`) and
//! `assets/codex`, read when first needed from the data folder (`set_data_dir`), not embedded: an
//! edit of a text rebuilds nothing.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub mod facts;
pub mod guides;
pub mod markup;
pub mod tables;

/// The data folder the texts are read from, set once.
static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Sets the folder the texts are read from: the game's assets folder, which holds `lang/` and
/// `codex/guides/`. Only the first call counts, before the first text is read. Without it (the
/// tests, the wiki's export), the assets of the source tree.
pub fn set_data_dir(dir: PathBuf) {
    let _ = DATA_DIR.set(dir);
}

/// The folder the texts are read from (`set_data_dir`).
fn data_dir() -> &'static Path {
    DATA_DIR.get_or_init(shared::paths::source_assets)
}

/// The text of the file `path` of the data folder, if it can be read.
fn try_read_data(path: &str) -> Option<String> {
    shared::web_files::read_to_string(&data_dir().join(path)).ok()
}

/// The files of the folder `path` of the data folder, none when it cannot be read.
fn list_data(path: &str) -> Vec<PathBuf> {
    shared::web_files::read_dir(&data_dir().join(path)).unwrap_or_default()
}

/// The text of the file `path` of the data folder. The Codex cannot be shown without it: a file
/// missing stops the game, naming it.
fn read_data(path: &str) -> String {
    let path = data_dir().join(path);
    shared::web_files::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{} cannot be read: {e}", path.display()))
}
