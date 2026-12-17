//! Discord's Rich Presence: while Discord runs on the computer, the profile of the player says
//! that they play rustcraft, and what they do (the menus, solo, multiplayer, the official server
//! and its mini-game), with a button to the site and one to the Discord server.
//!
//! Discord is spoken to by its local socket only (`ipc`), never by the network, from a thread of
//! its own: nothing waits for it, and the frame never pays for it. The thread starts the first
//! time the status is wanted (Interface → "Discord status", on by default), tries to reach Discord
//! now and then while it is not there, and takes the status away when the player turns it off.
//! Desktop only: a phone or a page has no Discord to talk to.

use bevy::prelude::*;

use crate::i18n::tr;
use crate::network::session::SessionOrigin;
use crate::state::GameState;
use crate::ui::hud::round_hud::{RoundHud, RoundSeries};
use crate::ui::hud::waiting_room::WaitingRoom;
use crate::ui::settings::{DiscordStatusChoice, InterfaceSettings};

// The tests drive the worker with a connector of their own, never the socket.
#[cfg(all(
    not(test),
    not(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))
))]
mod ipc;
mod worker;

/// The application of the official bot, which the status is of.
#[cfg_attr(test, allow(dead_code))]
pub const APPLICATION_ID: &str = "1581064385202491584";
/// The site, behind the first button of the status.
#[cfg_attr(test, allow(dead_code))]
pub const SITE_URL: &str = "https://rustcraft.dev/";
/// The invitation behind the second button of the status: its own, to count who comes by it.
#[cfg_attr(test, allow(dead_code))]
pub const STATUS_INVITE: &str = "https://discord.gg/NstCRx3dqf";
/// The labels of the two buttons: names, the same in every language.
#[cfg_attr(test, allow(dead_code))]
pub const SITE_BUTTON: &str = "rustcraft.dev";
#[cfg_attr(test, allow(dead_code))]
pub const DISCORD_BUTTON: &str = "discord";

/// Whether this build can show a status: a desktop one.
pub const SUPPORTED: bool = cfg!(not(any(
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios"
)));

/// What the player is doing, as the status says it. Never the name of a world or the address of
/// a server: the profile is seen by others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Doing {
    Menu,
    Solo,
    Multiplayer,
    /// On the official network, in the mini-game named, if the client knows it.
    Official {
        game: Option<String>,
    },
}

/// What the status shows: its first line, and the one under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    pub details: String,
    pub state: Option<String>,
}

/// What the player is doing in the state `state` of the game, in the session `origin`, in the
/// mini-game `game` if one is known.
pub fn doing(state: GameState, origin: Option<&SessionOrigin>, game: Option<&str>) -> Doing {
    if state == GameState::Menu {
        return Doing::Menu;
    }
    match origin {
        None => Doing::Menu,
        Some(origin) if origin.is_world() => Doing::Solo,
        Some(origin) if origin.network().is_some() => Doing::Official {
            game: game.map(str::to_string),
        },
        Some(_) => Doing::Multiplayer,
    }
}

/// The longest line Discord takes.
const MAX_LINE: usize = 128;
/// The shortest: a shorter one is refused.
const MIN_LINE: usize = 2;

/// A line as Discord takes it, or none.
fn line(text: &str) -> Option<String> {
    let text: String = text.trim().chars().take(MAX_LINE).collect();
    (text.chars().count() >= MIN_LINE).then_some(text)
}

/// What the status shows of `doing`, in the language of the game.
pub fn activity(doing: &Doing) -> Activity {
    let (details, state) = match doing {
        Doing::Menu => (tr("discord.presence.menu"), None),
        Doing::Solo => (tr("discord.presence.solo"), None),
        Doing::Multiplayer => (tr("discord.presence.multiplayer"), None),
        Doing::Official { game } => (
            tr("discord.presence.official"),
            game.as_deref().and_then(line),
        ),
    };
    Activity {
        details: line(details).unwrap_or_else(|| "rustcraft".into()),
        state,
    }
}

/// The way to the thread that talks to Discord, once it is started, and the status last told.
#[derive(Resource, Default)]
pub struct DiscordPresence {
    worker: Option<worker::Handle>,
    told: Option<Option<Activity>>,
}

impl DiscordPresence {
    /// Whether the thread was ever started.
    #[cfg(test)]
    fn started(&self) -> bool {
        self.worker.is_some()
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<DiscordPresence>();
    if SUPPORTED {
        app.add_systems(Update, tell_discord);
    }
}

/// The mini-game of the official network the player is in: the title of the waiting room, kept
/// through the round that follows it, forgotten once neither shows.
fn current_game(
    known: &mut Option<String>,
    room: Option<&WaitingRoom>,
    round: Option<&RoundHud>,
    series: Option<&RoundSeries>,
) -> Option<String> {
    if let Some(view) = room.and_then(|room| room.0.as_ref()) {
        *known = Some(tr(&view.title).to_string());
    } else if round.is_none_or(|round| round.0.is_none())
        && series.is_none_or(|series| series.0.is_none())
    {
        *known = None;
    }
    known.clone()
}

/// Tells the thread the status to show, when it changes; starts it the first time one is wanted.
#[allow(clippy::too_many_arguments)]
fn tell_discord(
    settings: Res<InterfaceSettings>,
    state: Res<State<GameState>>,
    origin: Option<Res<SessionOrigin>>,
    room: Option<Res<WaitingRoom>>,
    round: Option<Res<RoundHud>>,
    series: Option<Res<RoundSeries>>,
    mut game: Local<Option<String>>,
    mut presence: ResMut<DiscordPresence>,
) {
    let game = current_game(
        &mut game,
        room.as_deref(),
        round.as_deref(),
        series.as_deref(),
    );
    let wanted = (settings.discord_status == DiscordStatusChoice::On)
        .then(|| activity(&doing(*state.get(), origin.as_deref(), game.as_deref())));
    if presence.told.as_ref() == Some(&wanted) {
        return;
    }
    // Off before it ever started: nothing to start, nothing to take away
    if wanted.is_none() && presence.worker.is_none() {
        presence.told = Some(None);
        return;
    }
    let handle = presence.worker.get_or_insert_with(worker::start);
    handle.want(wanted.clone());
    presence.told = Some(wanted);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::session::{Hop, NetworkSession};

    fn world() -> SessionOrigin {
        SessionOrigin::World {
            name: "my world".into(),
        }
    }

    fn server(network: bool) -> SessionOrigin {
        SessionOrigin::Server {
            name: "a server".into(),
            ip: "192.0.2.1:25000".into(),
            address: "192.0.2.1:25000".parse().unwrap(),
            realm: None,
            network: network.then(|| NetworkSession {
                host: "play.example".into(),
                lobby: "play.example:25000".into(),
                hop: Hop::Opened,
            }),
        }
    }

    #[test]
    fn each_kind_of_session_reads_as_what_the_player_does() {
        let (solo, multi, official) = (world(), server(false), server(true));
        assert_eq!(doing(GameState::Game, Some(&solo), None), Doing::Solo);
        assert_eq!(
            doing(GameState::Game, Some(&multi), Some("arena.name")),
            Doing::Multiplayer
        );
        assert_eq!(
            doing(GameState::Game, Some(&official), Some("Arena")),
            Doing::Official {
                game: Some("Arena".into())
            }
        );
        assert_eq!(
            doing(GameState::PreGameLoading, Some(&solo), None),
            Doing::Solo
        );
        // a session left behind by the last game is not played from the menus
        assert_eq!(doing(GameState::Menu, Some(&official), None), Doing::Menu);
        assert_eq!(doing(GameState::Game, None, None), Doing::Menu);
    }

    #[test]
    fn every_status_has_a_line_that_names_neither_the_world_nor_the_server() {
        let all = [
            Doing::Menu,
            Doing::Solo,
            Doing::Multiplayer,
            Doing::Official { game: None },
            Doing::Official {
                game: Some("Arena".into()),
            },
        ];
        let mut lines = Vec::new();
        for doing in &all {
            let activity = activity(doing);
            let length = activity.details.chars().count();
            assert!((MIN_LINE..=MAX_LINE).contains(&length), "{activity:?}");
            for line in [Some(&activity.details), activity.state.as_ref()]
                .into_iter()
                .flatten()
            {
                assert!(!line.contains("my world") && !line.contains("192.0.2.1"));
            }
            lines.push(activity.details);
        }
        // the menus, solo, multiplayer and the official server each read apart
        lines.dedup();
        assert_eq!(lines.len(), 4, "{lines:?}");
    }

    #[test]
    fn the_mini_game_is_said_under_the_official_server_and_cut_to_what_discord_takes() {
        let named = activity(&Doing::Official {
            game: Some("Arena".into()),
        });
        assert_eq!(named.state.as_deref(), Some("Arena"));
        let long = "a".repeat(MAX_LINE * 2);
        let cut = activity(&Doing::Official { game: Some(long) });
        assert_eq!(cut.state.map(|s| s.chars().count()), Some(MAX_LINE));
        // a name Discord would refuse is left out rather than sent
        let short = activity(&Doing::Official {
            game: Some("a".into()),
        });
        assert_eq!(short.state, None);
    }

    #[test]
    fn the_mini_game_is_kept_through_its_round_and_forgotten_after() {
        use shared::messages::{RoundHudView, WaitingRoomView};
        let mut known = None;
        let room = WaitingRoom(Some(WaitingRoomView {
            title: "Arena".into(),
            ..default()
        }));
        let empty_room = WaitingRoom(None);
        let round = RoundHud(Some(RoundHudView::default()));
        let no_round = RoundHud(None);
        let no_series = RoundSeries(None);
        let named = current_game(&mut known, Some(&room), Some(&no_round), Some(&no_series));
        assert!(named.is_some());
        assert_eq!(
            current_game(
                &mut known,
                Some(&empty_room),
                Some(&round),
                Some(&no_series)
            ),
            named
        );
        assert_eq!(
            current_game(
                &mut known,
                Some(&empty_room),
                Some(&no_round),
                Some(&no_series)
            ),
            None
        );
    }

    fn app(choice: DiscordStatusChoice) -> App {
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<GameState>()
            .insert_resource(InterfaceSettings {
                discord_status: choice,
                ..default()
            })
            .add_plugins(plugin);
        app
    }

    #[test]
    fn a_status_turned_off_never_starts_the_thread_that_reaches_discord() {
        let mut app = app(DiscordStatusChoice::Off);
        for _ in 0..3 {
            app.update();
        }
        assert!(!app.world().resource::<DiscordPresence>().started());
    }

    #[test]
    fn a_status_turned_on_starts_the_thread_once_and_tells_it_the_menus() {
        let mut app = app(DiscordStatusChoice::On);
        app.update();
        app.update();
        let presence = app.world().resource::<DiscordPresence>();
        assert!(presence.started());
        let told = presence.worker.as_ref().unwrap().told();
        assert_eq!(told, vec![Some(activity(&Doing::Menu))]);
    }

    #[test]
    fn a_status_turned_off_after_it_showed_is_taken_away() {
        let mut app = app(DiscordStatusChoice::On);
        app.update();
        app.world_mut()
            .resource_mut::<InterfaceSettings>()
            .discord_status = DiscordStatusChoice::Off;
        app.update();
        let presence = app.world().resource::<DiscordPresence>();
        let told = presence.worker.as_ref().unwrap().told();
        assert_eq!(told.last(), Some(&None));
    }
}
