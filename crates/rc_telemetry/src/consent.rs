//! Whether the player agreed to telemetry: their choice in this game, else that of their account,
//! made on the website. Kept in `telemetry.json` of the game folder, apart from `video.ron`, which
//! an older version of the game writes again without what it does not know: a refusal must last.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The file of the game folder. The launcher shares it between its installations.
pub const FILE: &str = "telemetry.json";

/// What the player chose in this game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Choice {
    /// As the account says; off without an account.
    #[default]
    Account,
    On,
    Off,
}

/// What an account said last: known at the next start before the hub answers, and without a
/// connection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountSays {
    pub account: String,
    pub on: bool,
}

/// The choices of `telemetry.json`: the performance data and the crashes (`choice`, `account`),
/// then the reports of `/claude` (`claude`, `claude_account`), each with what the account said of
/// it. A file of a version before the reports reads them as *My account*, unheard: off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Consent {
    pub choice: Choice,
    pub account: Option<AccountSays>,
    /// The player's choice for the reports of `/claude`.
    pub claude: Choice,
    /// What the account said last of the reports of `/claude` (its second switch).
    pub claude_account: Option<AccountSays>,
}

impl Consent {
    /// What the game folder keeps, or none when nothing was chosen nor heard yet.
    pub fn load(game_folder: &Path) -> Option<Self> {
        let text = std::fs::read(game_folder.join(FILE)).ok()?;
        serde_json::from_slice(&text).ok()
    }

    /// What the game folder keeps; with nothing there yet, the player agreed if they had turned
    /// the performance data on in a version before this file (`legacy`), which is then kept.
    pub fn of_game(game_folder: &Path, legacy: bool) -> Self {
        Self::load(game_folder).unwrap_or_else(|| {
            let consent = Self {
                choice: if legacy { Choice::On } else { Choice::Account },
                ..Self::default()
            };
            if legacy {
                let _ = consent.save(game_folder);
            }
            consent
        })
    }

    pub fn save(&self, game_folder: &Path) -> std::io::Result<()> {
        let json = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        crate::write_atomically(&game_folder.join(FILE), &json)
    }

    /// Whether telemetry is on for the player logged in as `account`.
    pub fn on(&self, account: Option<&str>) -> bool {
        match self.choice {
            Choice::On => true,
            Choice::Off => false,
            Choice::Account => self.account_on(account),
        }
    }

    /// Whether `account` has it on, as far as it said.
    pub fn account_on(&self, account: Option<&str>) -> bool {
        said_on(self.account.as_ref(), account)
    }

    /// Whether the reports of `/claude` go for the player logged in as `account`: never logged
    /// out, whatever the choice.
    pub fn claude_on(&self, account: Option<&str>) -> bool {
        account.is_some()
            && match self.claude {
                Choice::On => true,
                Choice::Off => false,
                Choice::Account => self.claude_account_on(account),
            }
    }

    /// Whether `account` has its reports of `/claude` on, as far as it said.
    pub fn claude_account_on(&self, account: Option<&str>) -> bool {
        said_on(self.claude_account.as_ref(), account)
    }
}

fn said_on(says: Option<&AccountSays>, account: Option<&str>) -> bool {
    says.is_some_and(|says| says.on && Some(says.account.as_str()) == account)
}

/// Whether the game of `game_folder` sends its telemetry, read from its files now.
pub fn granted(game_folder: &Path) -> bool {
    Consent::load(game_folder).is_some_and(|consent| {
        let account = AccountKey::load(game_folder);
        consent.on(account.as_ref().map(|a| a.account.as_str()))
    })
}

/// What telemetry reads of `account.ron`.
#[derive(Clone, PartialEq, Deserialize)]
pub struct AccountKey {
    pub hub: String,
    pub account: String,
    pub session: String,
}

impl AccountKey {
    pub fn load(game_folder: &Path) -> Option<Self> {
        let path: PathBuf = game_folder.join("account.ron");
        ron::from_str(&std::fs::read_to_string(path).ok()?).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_account_turns_it_on_for_its_games_and_a_refusal_in_the_game_wins() {
        let says = |on| {
            Some(AccountSays {
                account: "a".into(),
                on,
            })
        };
        let consent = |choice, account| Consent {
            choice,
            account,
            ..Default::default()
        };
        assert!(consent(Choice::Account, says(true)).on(Some("a")));
        assert!(!consent(Choice::Account, says(false)).on(Some("a")));
        // another account, or none, did not agree to anything
        assert!(!consent(Choice::Account, says(true)).on(Some("b")));
        assert!(!consent(Choice::Account, says(true)).on(None));
        assert!(!consent(Choice::Off, says(true)).on(Some("a")));
        assert!(consent(Choice::On, None).on(None));
        assert!(!Consent::default().on(Some("a")));
    }

    #[test]
    fn the_claude_reports_go_only_logged_in_and_on_a_yes() {
        let says = |on| {
            Some(AccountSays {
                account: "a".into(),
                on,
            })
        };
        let consent = |claude, claude_account| Consent {
            claude,
            claude_account,
            ..Default::default()
        };
        assert!(
            !Consent::default().claude_on(Some("a")),
            "nothing goes unasked"
        );
        assert!(consent(Choice::Account, says(true)).claude_on(Some("a")));
        assert!(!consent(Choice::Account, says(false)).claude_on(Some("a")));
        assert!(!consent(Choice::Account, says(true)).claude_on(Some("b")));
        assert!(!consent(Choice::On, None).claude_on(None), "logged out");
        assert!(consent(Choice::On, None).claude_on(Some("a")));
        assert!(!consent(Choice::Off, says(true)).claude_on(Some("a")));
        // the two choices are apart
        let performance = Consent {
            choice: Choice::On,
            ..Default::default()
        };
        assert!(performance.on(Some("a")) && !performance.claude_on(Some("a")));
    }

    #[test]
    fn a_file_of_before_the_claude_reports_reads_them_off() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(
            folder.path().join(FILE),
            r#"{"choice": "on", "account": {"account": "a", "on": true}}"#,
        )
        .unwrap();
        let consent = Consent::load(folder.path()).expect("an old file reads");
        assert_eq!(consent.choice, Choice::On);
        assert!(consent.account_on(Some("a")));
        assert_eq!(consent.claude, Choice::Account);
        assert!(!consent.claude_on(Some("a")));
    }

    #[test]
    fn what_was_chosen_is_read_back_with_the_account_logged_in() {
        let folder = tempfile::tempdir().unwrap();
        assert!(!granted(folder.path()));
        Consent {
            choice: Choice::Account,
            account: Some(AccountSays {
                account: "a".into(),
                on: true,
            }),
            ..Default::default()
        }
        .save(folder.path())
        .unwrap();
        assert!(!granted(folder.path()), "logged out");
        std::fs::write(
            folder.path().join("account.ron"),
            r#"(hub: "https://h", username: "Ann", account: "a", session: "s", device_key: "k", certificate: None)"#,
        )
        .unwrap();
        assert!(granted(folder.path()));
    }
}
