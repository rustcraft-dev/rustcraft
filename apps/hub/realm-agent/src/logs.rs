//! The logs of the worlds that stopped. Docker drops a container's logs with the container, and a
//! round of the official network lasts minutes: the agent copies them to a file first, and
//! removes the files older than `log_days`.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use bollard::query_parameters::LogsOptionsBuilder;
use bollard::Docker;
use futures::StreamExt;
use time::OffsetDateTime;
use tokio::io::{AsyncWriteExt, BufWriter};

/// How long a copy may hold the removal of its container. The logs are 30 MB at most.
const COPY_TIMEOUT: Duration = Duration::from_secs(20);

/// The file of the logs of the container `name` removed at `at`:
/// `rustcraft-realm-<uuid>-20261213T021336Z.log`.
fn file_name(name: &str, at: OffsetDateTime) -> String {
    format!(
        "{name}-{:04}{:02}{:02}T{:02}{:02}{:02}Z.log",
        at.year(),
        u8::from(at.month()),
        at.day(),
        at.hour(),
        at.minute(),
        at.second()
    )
}

/// Copies the logs of the container `name` to a file of `dir`, each line after its time. What
/// was copied stays when the copy fails or takes too long.
pub async fn keep(docker: &Docker, dir: &Path, name: &str) -> anyhow::Result<PathBuf> {
    tokio::fs::create_dir_all(dir).await?;
    let path = dir.join(file_name(name, OffsetDateTime::now_utc()));
    let mut file = BufWriter::new(tokio::fs::File::create(&path).await?);
    let options = LogsOptionsBuilder::default()
        .stdout(true)
        .stderr(true)
        .timestamps(true)
        .build();
    let copied = tokio::time::timeout(COPY_TIMEOUT, async {
        let mut logs = docker.logs(name, Some(options));
        while let Some(output) = logs.next().await {
            file.write_all(&output?.into_bytes()).await?;
        }
        anyhow::Ok(())
    })
    .await;
    file.flush().await?;
    copied??;
    Ok(path)
}

/// Removes the logs of `dir` written more than `days` days before `now`.
pub fn purge(dir: &Path, days: u32, now: SystemTime) -> std::io::Result<usize> {
    let kept = Duration::from_secs(u64::from(days) * 24 * 60 * 60);
    let mut removed = 0;
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let written = entry.metadata()?.modified()?;
        let is_log = entry.path().extension().is_some_and(|ext| ext == "log");
        if is_log && now.duration_since(written).is_ok_and(|age| age > kept) {
            std::fs::remove_file(entry.path())?;
            removed += 1;
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_logs_past_their_days_are_removed() {
        let dir = std::env::temp_dir().join(format!("realm-logs-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let now = SystemTime::now();
        let hours_ago = |hours: u64| now - Duration::from_secs(hours * 60 * 60);
        for (name, written) in [
            ("old.log", hours_ago(14 * 24 + 1)),
            ("recent.log", hours_ago(14 * 24 - 1)),
            ("old.txt", hours_ago(100 * 24)),
        ] {
            let file = std::fs::File::create(dir.join(name)).unwrap();
            file.set_modified(written).unwrap();
        }
        assert_eq!(purge(&dir, 14, now).unwrap(), 1);
        assert!(!dir.join("old.log").exists());
        assert!(dir.join("recent.log").exists());
        assert!(dir.join("old.txt").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
