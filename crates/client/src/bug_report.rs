//! `/bug` and its key (`GameAction::ReportBug`): the server keeps its journal apart
//! (`server::journal::report`) and names the folder of the report, where this game puts its side:
//! the film of the last moments (`replay::tape`) and a page that says which game saw them. All of
//! it stays on the computer of the player.

use std::path::Path;

use bevy::prelude::*;
use bevy_renet::RenetClient;
use shared::bug::{BugKept, BUG_REPORTS_DIR};
use shared::features::FeatureCodec;
use shared::messages::{ChatMessageRequest, ClientToServerMessage, ReplayView};
use shared::players::Player;
use shared::GameFolderPaths;

use crate::i18n::trf;
use crate::input::data::GameAction;
use crate::input::keyboard::is_action_just_pressed;
use crate::network::{IncomingFeatureMessage, SendGameMessageExtension};
use crate::player::CurrentPlayerMarker;
use crate::replay::file::{write_to, SavedReplay, EXTENSION};
use crate::replay::Replays;
use crate::state::{GameSet, GameState, KeyMap};
use crate::ui::assets::FONT_PATH;
use crate::ui::hud::UIMode;
use crate::ui::widgets::toast::{show_toast, ToastKind};
use crate::world::ClientWorldMap;

/// The page of the game in the folder of a report.
const PAGE: &str = "client.md";

pub fn bug_report_plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            report_with_the_key.after(GameSet::UiMode),
            keep_the_film.run_if(on_message::<IncomingFeatureMessage>),
        )
            .run_if(in_state(GameState::Game)),
    );
}

fn report_with_the_key(
    keys: Res<ButtonInput<KeyCode>>,
    key_map: Res<KeyMap>,
    ui_mode: Res<UIMode>,
    mut client: ResMut<RenetClient>,
) {
    if *ui_mode != UIMode::Typing && is_action_just_pressed(GameAction::ReportBug, &keys, &key_map)
    {
        client.send_game_message(ClientToServerMessage::ChatMessage(ChatMessageRequest {
            content: "/bug".to_string(),
        }));
    }
}

/// Puts the film and the page of this game in the folder the server named.
fn keep_the_film(
    mut news: MessageReader<IncomingFeatureMessage>,
    paths: Res<GameFolderPaths>,
    replays: Res<Replays>,
    map: Res<ClientWorldMap>,
    player: Query<&Player, With<CurrentPlayerMarker>>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    for IncomingFeatureMessage(message) in news.read() {
        if message.feature != BugKept::FEATURE {
            continue;
        }
        let Ok(BugKept { name }) = BugKept::decode(message) else {
            continue;
        };
        // the name comes from a server: a folder of the reports, and nowhere else
        if Path::new(&name)
            .file_name()
            .is_none_or(|plain| *plain != *name)
        {
            continue;
        }
        let folder = paths.game_folder_path.join(BUG_REPORTS_DIR).join(&name);
        let film = replays.tape.reel(0, u64::MAX).map(|reel| {
            let turned = reel.frames.len();
            SavedReplay::of(reel, the_whole_film(), turned, &map.blocks)
        });
        let stood = player.single().map(|player| {
            let look = player.camera_transform.forward();
            format!("At {:.2}, looking {look:.2?}.", player.position)
        });
        let page = page(film.is_some(), &stood.unwrap_or_default());
        let kept =
            std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(folder.join(PAGE), page));
        let (text, kind) = match kept {
            Ok(()) => (
                trf("bug.kept", &[("path", &folder.display())]),
                ToastKind::Info,
            ),
            Err(err) => (trf("bug.failed", &[("error", &err)]), ToastKind::Error),
        };
        show_toast(&mut commands, &text, kind, assets.load(FONT_PATH));
        let Some(film) = film else {
            continue;
        };
        let write = move || {
            let path = folder.join(format!("film.{EXTENSION}"));
            if let Err(why) = write_to(&film, &path) {
                warn!("No film in {}: {why}", path.display());
            }
        };
        // off the frame: a film is some megabytes
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(write);
        #[cfg(target_arch = "wasm32")]
        write();
    }
}

/// All the tape holds, once, at its own speed.
fn the_whole_film() -> ReplayView {
    ReplayView {
        from: 0,
        to: u64::MAX,
        speed: 1.0,
        focus: Vec::new(),
        passes: 1,
        votes: 0,
        voters: 0,
        voted: false,
        caption: default(),
    }
}

fn page(film: bool, stood: &str) -> String {
    let film = match film {
        true => {
            "`film.rcreplay` is what the player saw just before: copied to `replays/` of the game \
             folder, the menu Replays of the same version plays it."
        }
        false => "The game had no film of it.",
    };
    let build = crate::perf_report::info::build();
    let os = std::env::consts::OS;
    format!("# What the player saw\n\n{stood}\n\nGame {build}, {os}.\n\n{film}\n")
}
