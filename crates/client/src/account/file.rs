//! `account.ron` in the game folder: its [`AccountFile`] made, read, written and deleted.

use std::io;
use std::path::Path;
use web_time::{SystemTime, UNIX_EPOCH};

use rand::rngs::OsRng;
use rand::RngCore;
use ron::ser::PrettyConfig;
pub use rustcraft_protocol::account::AccountFile;
use rustcraft_protocol::api::AccountSummary;

use crate::storage;

/// A signed-in account with a new device key and no certificate yet.
pub fn signed_in(hub: &str, account: &AccountSummary, session: String) -> AccountFile {
    let mut seed = [0u8; 32];
    OsRng.fill_bytes(&mut seed);
    AccountFile::new(hub, account, session, &seed)
}

/// `None` when there is no file. A file that cannot be read is an error.
pub fn load(path: &Path) -> io::Result<Option<AccountFile>> {
    let text = match storage::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    ron::from_str(&text)
        .map(Some)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
}

/// Writes `file` atomically, with mode 0600 on Unix.
pub fn save(file: &AccountFile, path: &Path) -> io::Result<()> {
    let text = ron::ser::to_string_pretty(file, PrettyConfig::new()).map_err(io::Error::other)?;
    storage::write_atomically(path, text.as_bytes(), true)
}

/// Deletes the file, as logging out does. Fine when there is none.
pub fn forget(path: &Path) -> io::Result<()> {
    match storage::remove_file(path) {
        Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
        _ => Ok(()),
    }
}

/// The time now in Unix seconds.
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use uuid::Uuid;

    fn account() -> AccountSummary {
        AccountSummary {
            id: Uuid::from_u128(0x0102030405060708_090a0b0c0d0e0f10),
            username: "Alex".into(),
        }
    }

    fn certified(expires_at: u64) -> AccountFile {
        AccountFile {
            certificate: Some("AQID".into()),
            signature: Some("AQID".into()),
            expires_at: Some(expires_at),
            ..signed_in("https://hub.test", &account(), "token".into())
        }
    }

    #[test]
    fn the_file_round_trips_and_is_private_to_its_owner() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("account.ron");
        let file = certified(1_000_000);

        save(&file, &path).unwrap();

        assert_eq!(load(&path).unwrap(), Some(file));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        assert!(!dir.path().join("account.ron.tmp").exists());
    }

    #[test]
    fn saving_over_a_file_with_wider_rights_leaves_it_private() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("account.ron");
        fs::write(&path, "old").unwrap();
        fs::write(dir.path().join("account.ron.tmp"), "stale").unwrap();

        save(&signed_in("h", &account(), "t".into()), &path).unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o077, 0);
        }
    }

    #[test]
    fn a_missing_file_is_no_account_and_a_broken_one_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("account.ron");
        assert_eq!(load(&path).unwrap(), None);
        fs::write(&path, "(not an account").unwrap();
        assert_eq!(load(&path).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn forgetting_removes_the_file_and_is_fine_without_one() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("account.ron");
        save(&signed_in("h", &account(), "t".into()), &path).unwrap();
        forget(&path).unwrap();
        assert!(!path.exists());
        forget(&path).unwrap();
    }

    #[test]
    fn the_debug_output_hides_the_session_and_the_device_key() {
        let file = signed_in("https://hub.test", &account(), "secret-token".into());
        let shown = format!(
            "{file:?} {:?}",
            crate::account::Account::LoggedIn(file.clone())
        );
        assert!(!shown.contains("secret-token"), "{shown}");
        assert!(!shown.contains(&file.device_key), "{shown}");
        assert!(shown.contains("Alex"), "{shown}");
    }

    #[test]
    fn every_account_gets_its_own_device_key() {
        let one = signed_in("h", &account(), "t".into());
        let two = signed_in("h", &account(), "t".into());
        assert_ne!(one.device_key, two.device_key);
        assert!(one.signing_key().is_some());
        let broken = AccountFile {
            device_key: "zz".into(),
            ..one
        };
        assert!(broken.signing_key().is_none());
    }
}
