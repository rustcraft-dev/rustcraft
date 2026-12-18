//! `rustcraft-hub reach-import <folder>`: pours answers of GitHub's traffic saved by hand
//! (`<folder>/<YYYY-MM-DD>/traffic_*.json`, the day being the one they were read) into
//! `reach_daily`, with the parser of the collector. Running it again changes nothing.

use std::path::Path;

use anyhow::Context;
use sqlx::PgPool;

use super::{
    github::{parse_traffic, Traffic},
    parse_day, store, Row, GITHUB_TRAFFIC,
};

/// The largest file read.
const MAX_FILE: u64 = 8 * 1024 * 1024;

/// The rows of every file of `folder`, and the files read.
pub fn read(folder: &Path) -> anyhow::Result<(Vec<Row>, Vec<String>)> {
    let mut days: Vec<_> = std::fs::read_dir(folder)
        .with_context(|| format!("reading {}", folder.display()))?
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            Some((parse_day(&name)?, entry.path()))
        })
        .collect();
    days.sort();
    let mut rows = Vec::new();
    let mut files = Vec::new();
    for (day, path) in days {
        let mut entries: Vec<_> = std::fs::read_dir(&path)?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect();
        entries.sort();
        for file in entries {
            let Some(kind) = file
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(Traffic::of_file)
            else {
                continue;
            };
            if std::fs::metadata(&file)?.len() > MAX_FILE {
                anyhow::bail!("{} is too large", file.display());
            }
            let value: serde_json::Value = serde_json::from_slice(&std::fs::read(&file)?)
                .with_context(|| format!("{} is not JSON", file.display()))?;
            let found = parse_traffic(kind, &value, day).with_context(|| {
                format!("{} is not an answer of GitHub's traffic", file.display())
            })?;
            rows.extend(found);
            files.push(file.display().to_string());
        }
    }
    Ok((rows, files))
}

/// Reads `folder` and writes its rows; what it did, for the operator.
pub async fn run(db: &PgPool, folder: &Path) -> anyhow::Result<String> {
    let (rows, files) = read(folder)?;
    if files.is_empty() {
        anyhow::bail!(
            "no traffic_*.json in a folder named by its day under {}",
            folder.display()
        );
    }
    store(db, GITHUB_TRAFFIC, &rows).await?;
    Ok(format!(
        "{} numbers of {} files written to reach_daily",
        rows.len(),
        files.len()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_saved_files_are_read_by_the_day_of_their_folder() {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/reach/fixtures");
        let root = std::env::temp_dir().join(format!("hub-reach-import-{}", uuid::Uuid::new_v4()));
        let day = root.join("2026-12-17");
        std::fs::create_dir_all(&day).unwrap();
        for name in ["traffic_views.json", "traffic_popular_referrers.json"] {
            std::fs::copy(fixtures.join(name), day.join(name)).unwrap();
        }
        // what is not a saved answer, or not in a folder of a day, is left alone
        std::fs::write(day.join("notes.txt"), "x").unwrap();
        std::fs::create_dir_all(root.join("misc")).unwrap();
        std::fs::copy(
            fixtures.join("traffic_views.json"),
            root.join("misc/traffic_views.json"),
        )
        .unwrap();
        let (rows, files) = read(&root).unwrap();
        assert_eq!(files.len(), 2);
        let read_on = parse_day("2026-12-17").unwrap();
        assert!(rows
            .iter()
            .filter(|row| row.metric.starts_with("referrer"))
            .all(|row| row.day == read_on));
        assert!(rows.iter().any(|row| row.metric == "views"));
        // a broken file stops the import rather than writing half of it
        std::fs::write(day.join("traffic_clones.json"), "{\"nope\": 1}").unwrap();
        assert!(read(&root).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
