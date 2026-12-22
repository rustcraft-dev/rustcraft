//! What says who the player is, taken out of the texts sent: the paths of their folders, which hold
//! their name, and the secrets of their account.

use std::path::Path;

use crate::consent::AccountKey;

/// What to replace, and by what.
pub type Private = Vec<(String, &'static str)>;

/// The game folder and the home folder, the longest first, so that the game folder goes before the
/// home folder holding it; then the session of the account. Each folder also as `{:?}` writes it,
/// which most lines of the log do: the backslashes of Windows are doubled there.
pub fn private(game_folder: &Path) -> Private {
    let mut folders = vec![(game_folder.display().to_string(), "<game folder>")];
    for home in ["HOME", "USERPROFILE"] {
        if let Some(home) = std::env::var_os(home) {
            folders.push((home.to_string_lossy().into_owned(), "~"));
        }
    }
    let mut all = as_written(folders);
    if let Some(account) = AccountKey::load(game_folder) {
        all.push((account.session, "<session>"));
    }
    all.retain(|(text, _)| text.len() > 2);
    all.sort_by_key(|(text, _)| std::cmp::Reverse(text.len()));
    all
}

/// `folders`, and each as `{:?}` writes it when that differs.
fn as_written(folders: Private) -> Private {
    let mut all = Private::new();
    for (folder, with) in folders {
        let quoted = format!("{folder:?}");
        let quoted = &quoted[1..quoted.len() - 1];
        if quoted != folder {
            all.push((quoted.to_string(), with));
        }
        all.push((folder, with));
    }
    all
}

/// `text` without what `private` names.
pub fn scrub(text: &str, private: &Private) -> String {
    private.iter().fold(text.to_string(), |text, (what, with)| {
        text.replace(what.as_str(), with)
    })
}

/// `json` without what `private` names, as it is written in JSON too.
pub fn scrub_json(json: &str, private: &Private) -> String {
    let mut all = private.clone();
    for (what, with) in private {
        if let Ok(quoted) = serde_json::to_string(what) {
            all.push((quoted[1..quoted.len() - 1].to_string(), with));
        }
    }
    all.sort_by_key(|(text, _)| std::cmp::Reverse(text.len()));
    scrub(json, &all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_loses_the_player_s_paths_as_json_writes_them() {
        let private = vec![
            ("C:\\Users\\ann\\rc".to_string(), "<game folder>"),
            ("C:\\Users\\ann".to_string(), "~"),
        ];
        let json = serde_json::json!({ "log": "C:\\Users\\ann\\rc\\a.ron and C:\\Users\\ann\\b" })
            .to_string();
        assert_eq!(
            scrub_json(&json, &private),
            r#"{"log":"<game folder>\\a.ron and ~\\b"}"#
        );
    }

    #[test]
    fn a_path_of_windows_loses_the_player_s_name_however_the_log_writes_it() {
        let folder = "C:\\Users\\ann\\rc";
        let private = private(Path::new(folder));
        for said in [
            format!("Not read: {:?}", format!("{folder}\\video.ron")),
            format!("Not read: {folder}\\video.ron"),
        ] {
            let sent = scrub(&said, &private);
            assert!(!sent.contains("ann"), "{sent}");
            let json = serde_json::json!({ "log": said }).to_string();
            let sent = scrub_json(&json, &private);
            assert!(!sent.contains("ann"), "{sent}");
        }
    }

    #[test]
    fn the_log_lines_sent_lose_the_player_s_paths() {
        let private = vec![
            ("/home/ann/.rustcraft".to_string(), "<game folder>"),
            ("/home/ann".to_string(), "~"),
        ];
        assert_eq!(
            scrub(
                "Cannot read \"/home/ann/.rustcraft/account.ron\" nor /home/ann/x",
                &private
            ),
            "Cannot read \"<game folder>/account.ron\" nor ~/x"
        );
    }
}
