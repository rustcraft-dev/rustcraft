//! Whether the player agreed to telemetry: what they set on this device, else what their account
//! says, made on the website. A device set apart from its account keeps its value while the two
//! differ, and follows the account again once they agree (`Consent::settle`). Kept in `telemetry.json` of the game folder, apart from `video.ron`, which
//! an older version of the game writes again without what it does not know: a refusal must last.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The file of the game folder. The launcher shares it between its installations.
pub const FILE: &str = "telemetry.json";

/// What the game sends, each with its own consent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    /// The performance data, the log and the crashes.
    Performance,
    /// The reports of `/claude`.
    Claude,
}

/// What the player set on this device.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Choice {
    /// Nothing: as the account says; off without an account.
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
/// it and the account it was set for. A file of a version before the reports reads them as
/// following an account unheard: off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Consent {
    pub choice: Choice,
    pub account: Option<AccountSays>,
    /// The account logged in when `choice` was set: it holds for no other. None when it was set
    /// logged out, or by a version before this field: it holds for every account.
    pub choice_of: Option<String>,
    /// The player's choice for the reports of `/claude`.
    pub claude: Choice,
    /// What the account said last of the reports of `/claude` (its second switch).
    pub claude_account: Option<AccountSays>,
    /// As `choice_of`, for `claude`.
    pub claude_of: Option<String>,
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
        self.sends(Topic::Performance, account)
    }

    /// Whether the reports of `/claude` go for the player logged in as `account`: never logged
    /// out, whatever was set.
    pub fn claude_on(&self, account: Option<&str>) -> bool {
        self.sends(Topic::Claude, account)
    }

    /// Whether `topic` goes for the player logged in as `account`.
    pub fn sends(&self, topic: Topic, account: Option<&str>) -> bool {
        if topic == Topic::Claude && account.is_none() {
            return false;
        }
        self.set_apart(topic, account)
            .unwrap_or_else(|| self.account_says(topic, account) == Some(true))
    }

    /// What `account` said of `topic`, none when it was not heard yet.
    pub fn account_says(&self, topic: Topic, account: Option<&str>) -> Option<bool> {
        let says = match topic {
            Topic::Performance => &self.account,
            Topic::Claude => &self.claude_account,
        };
        says.as_ref()
            .filter(|says| Some(says.account.as_str()) == account)
            .map(|says| says.on)
    }

    /// What this device was set to for `topic`, when that is not what `account` says: none when it
    /// follows the account.
    pub fn set_apart(&self, topic: Topic, account: Option<&str>) -> Option<bool> {
        let (choice, of) = match topic {
            Topic::Performance => (self.choice, &self.choice_of),
            Topic::Claude => (self.claude, &self.claude_of),
        };
        let on = match choice {
            Choice::Account => return None,
            Choice::On => true,
            Choice::Off => false,
        };
        let holds = of.is_none() || of.as_deref() == account;
        (holds && self.account_says(topic, account) != Some(on)).then_some(on)
    }

    /// Sets `topic` on this device, for the player logged in as `account`; the value the account
    /// has makes the device follow it again.
    pub fn set(&mut self, topic: Topic, on: bool, account: Option<&str>) {
        let choice = if on { Choice::On } else { Choice::Off };
        let of = account.map(str::to_string);
        match topic {
            Topic::Performance => (self.choice, self.choice_of) = (choice, of),
            Topic::Claude => (self.claude, self.claude_of) = (choice, of),
        }
        self.settle(account);
    }

    /// Forgets what this device was set to where `account` now says the same: from then on it
    /// follows the account. Returns whether anything changed.
    pub fn settle(&mut self, account: Option<&str>) -> bool {
        let mut settled = false;
        for topic in [Topic::Performance, Topic::Claude] {
            let says = self.account_says(topic, account);
            let (choice, of) = match topic {
                Topic::Performance => (&mut self.choice, &mut self.choice_of),
                Topic::Claude => (&mut self.claude, &mut self.claude_of),
            };
            let agrees = match choice {
                Choice::Account => false,
                Choice::On => says == Some(true),
                Choice::Off => says == Some(false),
            };
            if agrees && (of.is_none() || of.as_deref() == account) {
                (*choice, *of) = (Choice::Account, None);
                settled = true;
            }
        }
        settled
    }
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

    fn heard(topic: Topic, account: &str, on: bool, consent: &mut Consent) {
        let says = Some(AccountSays {
            account: account.into(),
            on,
        });
        match topic {
            Topic::Performance => consent.account = says,
            Topic::Claude => consent.claude_account = says,
        }
        consent.settle(Some(account));
    }

    #[test]
    fn a_device_set_apart_holds_until_the_account_agrees_then_follows_it() {
        for topic in [Topic::Performance, Topic::Claude] {
            let mut consent = Consent::default();
            let a = Some("a");
            heard(topic, "a", true, &mut consent);
            assert!(consent.sends(topic, a), "a new device follows the account");
            consent.set(topic, false, a);
            assert_eq!(consent.set_apart(topic, a), Some(false));
            heard(topic, "a", true, &mut consent);
            assert!(!consent.sends(topic, a), "heard again, the refusal holds");

            heard(topic, "a", false, &mut consent);
            assert_eq!(consent.set_apart(topic, a), None);
            heard(topic, "a", true, &mut consent);
            assert!(consent.sends(topic, a), "it follows the account again");

            consent.set(topic, false, a);
            consent.set(topic, true, a);
            assert_eq!(consent.set_apart(topic, a), None, "back to the same value");
        }
    }

    #[test]
    fn what_was_set_for_an_account_says_nothing_for_another_nor_logged_out() {
        for topic in [Topic::Performance, Topic::Claude] {
            let mut consent = Consent::default();
            heard(topic, "a", false, &mut consent);
            consent.set(topic, true, Some("a"));
            assert!(consent.sends(topic, Some("a")));
            assert!(!consent.sends(topic, None));
            heard(topic, "b", false, &mut consent);
            assert!(!consent.sends(topic, Some("b")));
        }
    }

    #[test]
    fn a_refusal_before_the_account_is_heard_is_kept() {
        let mut consent = Consent::default();
        consent.set(Topic::Performance, true, None);
        assert!(consent.on(None), "the performance data goes logged out");
        consent.set(Topic::Performance, false, None);
        heard(Topic::Performance, "a", true, &mut consent);
        assert!(!consent.on(Some("a")));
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
        assert!(consent.on(Some("a")));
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
