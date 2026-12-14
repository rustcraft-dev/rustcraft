//! The performance report: with the performance data on in the Video settings, it records the
//! game and is written when the player leaves the world. Off, nothing records.

use std::path::{Path, PathBuf};

use accesskit::Role;
use bevy::input::keyboard::KeyCode;

use super::game::{enter_world, enter_world_with};
use super::harness::{Options, SERVER};
use super::locator::Locator as L;
use super::seed::GameFolder;
use crate::account::test_hub::TestHub;
use crate::constants::INTERFACE_SETTINGS_PATH;
use crate::perf_report::recorder::Recorder;
use crate::perf_report::REPORTS_FOLDER;

fn reports(folder: &Path) -> Vec<PathBuf> {
    let mut reports: Vec<PathBuf> = std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "txt"))
                .collect()
        })
        .unwrap_or_default();
    reports.sort();
    reports
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_report_records_the_game_and_is_written_on_leaving() {
    let folder = GameFolder::new()
        .with_world("Perf")
        .with_file("video.ron", "(perf_data: true)")
        .with_file(INTERFACE_SETTINGS_PATH, "(hints: Off)");
    // the data goes to the hub too: to one that answers nothing, not the real one
    let hub = TestHub::routes(Vec::new());
    let options = Options {
        hub: Some(hub.url.clone()),
        ..Options::default()
    };
    let mut h = enter_world_with(folder, "Perf", options);
    h.wait_until("a second of play recorded", SERVER, |w| {
        w.get_resource::<Recorder>().is_some_and(|r| {
            r.seconds.iter().any(|s| {
                s.state == "Game"
                    && s.minimap.frames > 0
                    && s.server.is_some_and(|server| server.fixed_ticks.is_some())
            })
        })
    });

    h.press(KeyCode::Escape);
    h.click(&L::role_lang(Role::Button, "pause.save_quit"));
    h.wait_for(&L::lang("home.singleplayer"), SERVER);
    let written = h.folder().join(REPORTS_FOLDER);
    h.wait_until("a report written on leaving", SERVER, |_| {
        let reports = reports(&written);
        reports.len() == 1 && reports[0].with_extension("json").exists()
    });
    let text = std::fs::read_to_string(&reports(&written)[0]).unwrap();
    for expected in [
        "# Rustcraft performance report",
        "(left the world)",
        "## Verdict",
        "In game: ",
        "solo world \"Perf\"",
        "## Minimap diagnostics",
        "## Server tick diagnostics",
        "## Timeline",
        "## Integrated server",
        "## Glossary",
    ] {
        assert!(
            text.contains(expected),
            "{expected:?} missing from:\n{text}"
        );
    }
    let data: serde_json::Value = serde_json::from_slice(
        &std::fs::read(reports(&written)[0].with_extension("json")).unwrap(),
    )
    .unwrap();
    assert!(data["seconds"].as_array().unwrap().iter().any(|s| {
        s["in_game"] == true
            && s["minimap"]["frames"].as_u64().unwrap_or(0) > 0
            && s["server"]["fixed_tick"]["n"].as_u64().unwrap_or(0) > 0
    }));
    if std::env::var_os("BENCH_SYSTEMS").is_some() {
        assert!(
            data["names"]
                .as_array()
                .unwrap()
                .iter()
                .any(|name| name == "wgpu.submit"),
            "the renderer submitted work but its wgpu span was absent"
        );
    }
    // the integrated server's loop is measured, and some messages came from it
    assert!(text.contains("ticks/s (20 expected)"), "{text}");
    assert!(text.contains("Messages received by kind:"), "{text}");
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn off_nothing_records_and_no_report_is_written() {
    let mut h = enter_world(GameFolder::new().with_world("Quiet"), "Quiet");
    assert!(!h.world().contains_resource::<Recorder>());
    h.press(KeyCode::Escape);
    h.click(&L::role_lang(Role::Button, "pause.save_quit"));
    h.wait_for(&L::lang("home.singleplayer"), SERVER);
    assert!(!h.folder().join(REPORTS_FOLDER).exists());
}
