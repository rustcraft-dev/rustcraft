//! The account page: what the hub tells the launcher of the account it is signed in to, and the
//! changes the page asks for. The same page as rustcraft.dev/account/ (`apps/web/account`), read with
//! the game's session (`account.ron`) through the game's routes rather than the site's, which
//! take only the site's cookie:
//!
//! - `GET /v1/me`: the name, the day the account was made and its roles (the hub tells the game
//!   `admin` and `host` only, never `moderator`);
//! - `GET /v1/network/profile`: the rounds played and won and the coins on the official server;
//! - `GET /v1/friends` and the changes of `/v1/friends/*`: the friends, the requests both ways,
//!   the players blocked and the friend settings, as the game's friends panel;
//! - `GET /v1/cloud/worlds`, `DELETE /v1/cloud/worlds/{id}` and `GET .../archive`: the worlds in
//!   the cloud.
//!
//! The skin the hub keeps (the one worn in the last round on the network) is the site's only: the
//! page shows the skin the game wears, from `skin.ron` of the game folder.
//!
//! The requests are built and read by pure functions and sent through [`Transport`], as in
//! `crate::account`.

use std::{
    io::{self, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    account::{ErrorBody, Failure, Request, Response, Transport},
    friends::{Account, GameNames, Presence},
    i18n::{self, fill, Texts},
};

/// The web admin, opened in the browser for an admin. Its sign-in ticket
/// (`POST /v1/account/admin-ticket`) takes the site's cookie only: the admin asks to log in.
pub const ADMIN_URL: &str = "https://hub.rustcraft.dev/admin/";

/// The account, as `GET /v1/me` tells it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Me {
    pub username: String,
    /// `admin`, `host`: the roles the hub tells the game.
    #[serde(default)]
    pub roles: Vec<String>,
    /// Unix seconds.
    #[serde(default)]
    pub created_at: u64,
}

impl Me {
    /// Whether the account may open the web admin. A moderator may too, but the hub does not
    /// tell the game that role.
    pub fn staff(&self) -> bool {
        self.roles.iter().any(|role| role == "admin")
    }
}

/// The account's record on the official server (`GET /v1/network/profile`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Record {
    #[serde(default)]
    pub coins: u64,
    #[serde(default)]
    pub played: u32,
    #[serde(default)]
    pub wins: u32,
}

/// Another account, by its id and its name.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Player {
    pub account: String,
    pub name: String,
}

/// A friend, and where it is.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Friend {
    pub account: String,
    pub name: String,
    pub presence: Presence,
    #[serde(default)]
    pub joinable: bool,
    /// Its level on the official network, once it played a round there.
    #[serde(default)]
    pub level: Option<u32>,
    #[serde(default)]
    pub friends_for_secs: u64,
}

impl Friend {
    pub fn player(&self) -> Player {
        Player {
            account: self.account.clone(),
            name: self.name.clone(),
        }
    }
}

/// A request to be friends, from or to `player`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct FriendRequest {
    pub player: Player,
    #[serde(default)]
    pub sent_secs: u64,
}

/// What the account lets its friends and the others do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub accept_requests: bool,
    pub appear_offline: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            accept_requests: true,
            appear_offline: false,
        }
    }
}

/// `GET /v1/friends`: what the friends' panel shows. The invites to play are the game's.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct FriendsView {
    /// Those online first, then by name: the hub's order.
    #[serde(default)]
    pub friends: Vec<Friend>,
    #[serde(default)]
    pub incoming: Vec<FriendRequest>,
    #[serde(default)]
    pub outgoing: Vec<FriendRequest>,
    #[serde(default)]
    pub blocked: Vec<Player>,
    #[serde(default)]
    pub settings: Settings,
}

impl FriendsView {
    /// The friends online, then those offline, each in the hub's order.
    pub fn groups(&self) -> (Vec<&Friend>, Vec<&Friend>) {
        self.friends
            .iter()
            .partition(|friend| !matches!(friend.presence, Presence::Offline { .. }))
    }

    /// The requests of the Requests tab, both ways.
    pub fn requests(&self) -> usize {
        self.incoming.len() + self.outgoing.len()
    }
}

/// The dot of a friend, as the game's: online, busy in a game it cannot be joined in, offline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dot {
    Online,
    Busy,
    Offline,
}

pub fn dot(friend: &Friend) -> Dot {
    match friend.presence {
        Presence::Offline { .. } => Dot::Offline,
        Presence::Game { .. } if !friend.joinable => Dot::Busy,
        _ => Dot::Online,
    }
}

/// A world the account keeps in the cloud.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CloudWorld {
    pub id: String,
    pub name: String,
    pub size: u64,
    /// Unix seconds.
    #[serde(default)]
    pub uploaded_at: u64,
    #[serde(default)]
    pub device: Option<String>,
    /// The archive before the last upload, kept by the hub: only whether there is one is shown.
    #[serde(default)]
    pub backup: Option<serde_json::Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct CloudLimits {
    #[serde(default)]
    pub max_worlds: u32,
    #[serde(default)]
    pub max_total_bytes: u64,
    #[serde(default)]
    pub used_bytes: u64,
}

impl CloudLimits {
    /// The share of the room used, 0 to 1.
    pub fn used(&self) -> f32 {
        (self.used_bytes as f64 / self.max_total_bytes.max(1) as f64).clamp(0.0, 1.0) as f32
    }
}

/// `GET /v1/cloud/worlds`
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct CloudList {
    /// Last uploaded first.
    #[serde(default)]
    pub worlds: Vec<CloudWorld>,
    /// Whether the account may upload: only admins, for now.
    #[serde(default)]
    pub can_upload: bool,
    #[serde(default)]
    pub limits: CloudLimits,
}

/// Everything the page shows. Only the account itself must come: a part that did not shows
/// why in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub me: Me,
    pub record: Result<Record, Failure>,
    pub friends: Result<FriendsView, Failure>,
    pub cloud: Result<CloudList, Failure>,
}

/// Why the page has nothing to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// No `account.ron`, or a session the hub no longer knows.
    SignedOut,
    Failed(Failure),
}

impl From<Failure> for Problem {
    fn from(failure: Failure) -> Self {
        if unauthorized(&failure) {
            Problem::SignedOut
        } else {
            Problem::Failed(failure)
        }
    }
}

/// Whether the hub refused the session: it no longer knows it.
pub fn unauthorized(failure: &Failure) -> bool {
    matches!(failure, Failure::Refused { code, .. } if code == "unauthorized")
}

/// The hub's answer to a call of the account, as `T`: a refusal keeps its code and sentence.
pub fn read<T: serde::de::DeserializeOwned>(
    answer: Result<Response, String>,
) -> Result<T, Failure> {
    let response = read_status(answer)?;
    serde_json::from_str(&response.body).map_err(|_| Failure::Malformed)
}

/// The hub's answer, when it says yes.
fn read_status(answer: Result<Response, String>) -> Result<Response, Failure> {
    let response = answer.map_err(|_| Failure::Unreachable)?;
    if (200..300).contains(&response.status) {
        return Ok(response);
    }
    match serde_json::from_str::<ErrorBody>(&response.body) {
        Ok(body) => Err(Failure::Refused {
            code: body.error,
            message: body.message,
        }),
        Err(_) if response.status == 401 => Err(Failure::Refused {
            code: "unauthorized".into(),
            message: String::new(),
        }),
        // A proxy's page of error: the hub behind it is not there
        Err(_) if response.status >= 500 => Err(Failure::Unreachable),
        Err(_) => Err(Failure::Malformed),
    }
}

fn get(path: &str, session: &str) -> Request {
    Request {
        method: "GET",
        path: path.into(),
        session: Some(session.into()),
        body: None,
    }
}

/// Reads the whole page, one call after the other: the account first, which must answer.
pub fn fetch(transport: &dyn Transport, account: &Account) -> Result<Page, Problem> {
    let hub = account.hub.trim_end_matches('/');
    let ask = |path: &str| transport.send(hub, &get(path, &account.session));
    let me: Me = read(ask("/v1/me"))?;
    Ok(Page {
        me,
        record: read(ask("/v1/network/profile")),
        friends: read(ask("/v1/friends")),
        cloud: read(ask("/v1/cloud/worlds")),
    })
}

/// Reads the friends again, after a change or while the page stays open.
pub fn fetch_friends(transport: &dyn Transport, account: &Account) -> Result<FriendsView, Failure> {
    let hub = account.hub.trim_end_matches('/');
    read(transport.send(hub, &get("/v1/friends", &account.session)))
}

/// A change the page asks of the hub.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// A friend request to the player of this name (any case).
    SendRequest(String),
    Accept(Player),
    /// Declines the request of the player.
    Decline(Player),
    /// Cancels the request sent to the player.
    Cancel(Player),
    Remove(Player),
    Block(Player),
    Unblock(Player),
    Settings(Settings),
    DeleteWorld {
        id: String,
        name: String,
    },
}

/// What a change did, for the page to say so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Done {
    /// The request waits for the player's answer: their name as the hub writes it.
    Sent(String),
    /// The player had sent one already: friends now.
    NowFriends(String),
    Ok,
}

/// A segment of a path, as an id goes in it: what is not a letter, a digit or `-` is escaped.
fn segment(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

impl Action {
    /// Whether it touches the friends (read again after it) rather than the cloud.
    pub fn about_friends(&self) -> bool {
        !matches!(self, Action::DeleteWorld { .. })
    }

    /// The request that carries it out with `session`.
    pub fn request(&self, session: &str) -> Request {
        let call = |method: &'static str, path: String, body: Option<String>| Request {
            method,
            path,
            session: Some(session.to_string()),
            body,
        };
        let friend = |player: &Player| segment(&player.account);
        match self {
            Action::SendRequest(name) => call(
                "POST",
                "/v1/friends/requests".into(),
                Some(serde_json::json!({ "name": name.trim() }).to_string()),
            ),
            Action::Accept(player) => call(
                "POST",
                format!("/v1/friends/requests/{}/accept", friend(player)),
                None,
            ),
            Action::Decline(player) | Action::Cancel(player) => call(
                "DELETE",
                format!("/v1/friends/requests/{}", friend(player)),
                None,
            ),
            Action::Remove(player) => {
                call("DELETE", format!("/v1/friends/{}", friend(player)), None)
            }
            Action::Block(player) => call(
                "PUT",
                format!("/v1/friends/blocks/{}", friend(player)),
                None,
            ),
            Action::Unblock(player) => call(
                "DELETE",
                format!("/v1/friends/blocks/{}", friend(player)),
                None,
            ),
            Action::Settings(settings) => call(
                "PUT",
                "/v1/friends/settings".into(),
                Some(serde_json::to_string(settings).expect("two booleans make JSON")),
            ),
            Action::DeleteWorld { id, .. } => {
                call("DELETE", format!("/v1/cloud/worlds/{}", segment(id)), None)
            }
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
enum Outcome {
    Sent { player: Player },
    Friends { player: Player },
}

/// Carries out `action` on the hub of `account`.
pub fn perform(
    transport: &dyn Transport,
    account: &Account,
    action: &Action,
) -> Result<Done, Failure> {
    let hub = account.hub.trim_end_matches('/');
    let answer = transport.send(hub, &action.request(&account.session));
    match action {
        Action::SendRequest(_) => Ok(match read::<Outcome>(answer)? {
            Outcome::Sent { player } => Done::Sent(player.name),
            Outcome::Friends { player } => Done::NowFriends(player.name),
        }),
        _ => read_status(answer).map(|_| Done::Ok),
    }
}

/// What the page says after `action` did `done`, in the game's words; the settings say it
/// themselves.
pub fn done_text(t: &Texts, action: &Action, done: &Done) -> Option<String> {
    Some(match (done, action) {
        (Done::Sent(name), _) => fill(t.request_sent, &[name]),
        (Done::NowFriends(name), _) | (Done::Ok, Action::Accept(Player { name, .. })) => {
            fill(t.now_friends, &[name])
        }
        (Done::Ok, Action::Decline(player)) => fill(t.request_declined, &[&player.name]),
        (Done::Ok, Action::Cancel(player)) => fill(t.request_cancelled, &[&player.name]),
        (Done::Ok, Action::Remove(player)) => fill(t.friend_removed, &[&player.name]),
        (Done::Ok, Action::Block(player)) => fill(t.player_blocked, &[&player.name]),
        (Done::Ok, Action::Unblock(player)) => fill(t.player_unblocked, &[&player.name]),
        (Done::Ok, Action::DeleteWorld { name, .. }) => fill(t.world_deleted, &[name]),
        (Done::Ok, Action::Settings(_) | Action::SendRequest(_)) => return None,
    })
}

/// What the page says of a refused change: the reasons the game knows in its words, the hub's
/// sentence for the rest.
pub fn failure_text(t: &Texts, action: &Action, failure: &Failure, hub: &str) -> String {
    match (failure, action) {
        (Failure::Refused { code, .. }, Action::SendRequest(name)) if code == "not_found" => {
            fill(t.no_such_player, &[name.trim()])
        }
        (Failure::Refused { code, message }, _) => match code.as_str() {
            "requests_closed" => t.requests_closed.into(),
            "too_many_friends" => t.too_many_friends.into(),
            "rate_limited" => t.friends_rate_limited.into(),
            "not_friends" => t.not_friends.into(),
            _ if !message.is_empty() => message.clone(),
            _ => t.hub_malformed.into(),
        },
        (Failure::Unreachable, _) => {
            fill(t.account_unreachable, &[rustcraft_protocol::hub_host(hub)])
        }
        (Failure::Malformed, _) => t.hub_malformed.into(),
    }
}

/// Where a friend is, in the words of the game's friends panel (`friends.presence.*`), with the
/// names of the games and of their phases from the build's lang files.
pub fn presence_line(t: &Texts, game: &GameNames, presence: &Presence) -> String {
    match presence {
        Presence::Offline { seen_secs: None } => t.presence_offline.into(),
        Presence::Offline {
            seen_secs: Some(secs),
        } => fill(t.presence_seen, &[&i18n::ago_secs(t, *secs)]),
        Presence::Menus => t.presence_menus.into(),
        Presence::Solo => t.presence_solo.into(),
        Presence::Lobby => t.presence_lobby.into(),
        Presence::Game { game: id, phase } => {
            let playing = fill(t.presence_game, &[&game.name(id)]);
            match phase {
                Some(phase) => {
                    let name = game
                        .text(&format!("friends.phase.{phase}"))
                        .map(str::to_string)
                        .unwrap_or_else(|| phase.replace('_', " "));
                    format!("{playing} · {name}")
                }
                None => playing,
            }
        }
        Presence::Realm { name: Some(name) } => fill(t.presence_realm, &[name]),
        Presence::Realm { name: None } => t.presence_a_realm.into(),
        Presence::Hosting { guests, max } => {
            fill(t.presence_hosting, &[&guests.to_string(), &max.to_string()])
        }
        Presence::Guest { host } if host.is_empty() => t.presence_guest_hidden.into(),
        Presence::Guest { host } => fill(t.presence_guest, &[host]),
        Presence::Elsewhere => t.presence_elsewhere.into(),
        Presence::Other => t.presence_online.into(),
    }
}

/// How long two players have been friends.
pub fn friends_for(t: &Texts, secs: u64) -> String {
    match secs / 86_400 {
        0 => t.friends_since_today.into(),
        1 => t.friends_for_a_day.into(),
        days => fill(t.friends_for_days, &[&days.to_string()]),
    }
}

/// The skin the game wears: `skin.ron` of the game folder (`crates/client/src/player/skin.rs`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
enum SkinChoice {
    BuiltIn(String),
    Custom(String),
}

/// The first skin of the game, worn when none is chosen (`BUILT_IN_SKINS[0]`).
const DEFAULT_SKIN: &str = "Wanderer";

/// The side of a skin's texture, in pixels.
const SKIN_SIDE: u32 = 64;

/// The front of a skin: 16 by 32 pixels, RGBA.
pub struct SkinFront {
    /// The name of a skin of the game, or the file of one the player imported.
    pub name: String,
    pub pixels: Vec<u8>,
}

/// The skin the game wears, from the newest `skin.ron` of `folders`; a skin of the game is read
/// from the build's `data/`, an imported one from the folder's `skins/`. With none chosen, the
/// game's first, from the build or else the copy the launcher carries. `None` when the picture
/// of the chosen one is not there or does not read.
pub fn skin(folders: &[PathBuf], data: Option<&Path>) -> Option<SkinFront> {
    let chosen = folders
        .iter()
        .filter_map(|folder| {
            let path = folder.join("skin.ron");
            let modified = path.metadata().and_then(|m| m.modified()).ok()?;
            let choice: SkinChoice = ron::from_str(&std::fs::read_to_string(&path).ok()?).ok()?;
            Some((modified, folder, choice))
        })
        .max_by_key(|(modified, _, _)| *modified);
    let (name, path) = match chosen {
        Some((_, folder, SkinChoice::Custom(file))) if plain_file(&file) => {
            (file.clone(), folder.join("skins").join(file))
        }
        Some((_, _, SkinChoice::BuiltIn(name))) if plain_file(&name) => (
            name.clone(),
            data?.join("graphics/skins").join(format!("{name}.png")),
        ),
        _ => {
            let path = data.map(|data| {
                data.join("graphics/skins")
                    .join(format!("{DEFAULT_SKIN}.png"))
            });
            let image = match path.and_then(|path| image::open(path).ok()) {
                Some(image) => image,
                None => image::load_from_memory(DEFAULT_SKIN_PNG).ok()?,
            };
            return Some(SkinFront {
                name: DEFAULT_SKIN.to_string(),
                pixels: front(&image.to_rgba8())?,
            });
        }
    };
    let image = image::open(path).ok()?.to_rgba8();
    Some(SkinFront {
        name,
        pixels: front(&image)?,
    })
}

/// The game's first skin (`assets/graphics/skins/Wanderer.png`), for a launcher with no build
/// installed to read it from.
const DEFAULT_SKIN_PNG: &[u8] = include_bytes!("../assets/default-skin.png");

/// The side of a skin's head, in pixels.
pub const HEAD: usize = 8;

impl SkinFront {
    /// The face of the skin, its hat over it: 8 by 8 pixels, RGBA, from the top left.
    pub fn head(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEAD * HEAD * 4);
        for y in 0..HEAD {
            // The head is at x 4 to 11 of the front's first eight rows
            let at = (y * 16 + 4) * 4;
            out.extend_from_slice(&self.pixels[at..at + HEAD * 4]);
        }
        out
    }
}

/// A name that stays in its folder.
fn plain_file(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\']) && name != ".." && name != "."
}

/// The front of a 64x64 skin (or a 64x32 one, whose left arm and leg are the right ones,
/// mirrored, as the game reads them), as `apps/web/account`'s `SkinFront` draws it.
fn front(image: &image::RgbaImage) -> Option<Vec<u8>> {
    if image.width() != SKIN_SIDE || !(image.height() == SKIN_SIDE || image.height() == 32) {
        return None;
    }
    let legacy = image.height() == 32;
    let mut out = vec![0u8; 16 * 32 * 4];
    let mut copy = |sx: u32, sy: u32, w: u32, h: u32, dx: u32, dy: u32, mirror: bool| {
        for y in 0..h {
            for x in 0..w {
                let from = if mirror { sx + w - 1 - x } else { sx + x };
                let pixel = image.get_pixel(from, sy + y).0;
                let at = (((dy + y) * 16 + dx + x) * 4) as usize;
                // A layer over the head leaves its transparent pixels to what is under, and
                // shows it through its translucent ones
                let under: [u8; 4] = out[at..at + 4].try_into().expect("four bytes");
                out[at..at + 4].copy_from_slice(&over(pixel, under));
            }
        }
    };
    copy(8, 8, 8, 8, 4, 0, false); // head
    copy(40, 8, 8, 8, 4, 0, false); // hat
    copy(20, 20, 8, 12, 4, 8, false); // body
    copy(44, 20, 4, 12, 0, 8, false); // right arm
    copy(4, 20, 4, 12, 4, 20, false); // right leg
    if legacy {
        copy(44, 20, 4, 12, 12, 8, true);
        copy(4, 20, 4, 12, 8, 20, true);
    } else {
        copy(36, 52, 4, 12, 12, 8, false); // left arm
        copy(20, 52, 4, 12, 8, 20, false); // left leg
    }
    Some(out)
}

/// `top` laid over `under`, both RGBA with straight alpha.
fn over(top: [u8; 4], under: [u8; 4]) -> [u8; 4] {
    let (ta, ua) = (top[3] as f32 / 255.0, under[3] as f32 / 255.0);
    let alpha = ta + ua * (1.0 - ta);
    if alpha <= 0.0 {
        return [0; 4];
    }
    let mut out = [0u8; 4];
    for n in 0..3 {
        let value = (top[n] as f32 * ta + under[n] as f32 * ua * (1.0 - ta)) / alpha;
        out[n] = value.round().clamp(0.0, 255.0) as u8;
    }
    out[3] = (alpha * 255.0).round() as u8;
    out
}

/// The folder a world downloaded from the cloud goes to: the player's Downloads.
pub fn downloads_folder() -> PathBuf {
    let var = |name: &str| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    let home = if cfg!(windows) {
        var("USERPROFILE")
    } else {
        var("HOME")
    }
    .unwrap_or_default();
    // The folder of the XDG user dirs, as `xdg-user-dir DOWNLOAD` reads it
    let configured = (!cfg!(windows))
        .then(|| {
            let config = var("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
            std::fs::read_to_string(config.join("user-dirs.dirs")).ok()
        })
        .flatten()
        .and_then(|text| user_dirs_download(&text, &home));
    configured.unwrap_or_else(|| home.join("Downloads"))
}

/// `XDG_DOWNLOAD_DIR` of a `user-dirs.dirs`, `$HOME` expanded.
fn user_dirs_download(text: &str, home: &Path) -> Option<PathBuf> {
    let line = text
        .lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("XDG_DOWNLOAD_DIR="))?;
    let value = line.trim_matches('"');
    let path = match value.strip_prefix("$HOME") {
        Some(rest) => home.join(rest.trim_start_matches('/')),
        None => PathBuf::from(value),
    };
    path.is_absolute().then_some(path)
}

/// A file of `folder` for the world `name`, `<name>.rcw`, that none has yet: `<name> (2).rcw`
/// and on when it is taken. What could leave the folder or trouble a system becomes `_`.
pub fn archive_path(folder: &Path, name: &str) -> PathBuf {
    let clean: String = name
        .trim()
        .chars()
        .map(|ch| {
            if ch.is_control() || "/\\:*?\"<>|".contains(ch) {
                '_'
            } else {
                ch
            }
        })
        .collect();
    let clean = clean.trim_matches('.');
    let clean = if clean.is_empty() { "world" } else { clean };
    let mut path = folder.join(format!("{clean}.rcw"));
    let mut n = 2;
    while path.exists() {
        path = folder.join(format!("{clean} ({n}).rcw"));
        n += 1;
    }
    path
}

/// Downloads the archive of the world `id` into the player's Downloads, through a file beside
/// it that is renamed once whole. The file's path, or why not.
pub fn download_world(account: &Account, id: &str, name: &str) -> Result<PathBuf, String> {
    let folder = downloads_folder();
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let url = format!(
        "{}/v1/cloud/worlds/{}/archive",
        account.hub.trim_end_matches('/'),
        segment(id)
    );
    let mut response = crate::net::agent()
        .get(&url)
        .header("Authorization", &format!("Bearer {}", account.session))
        .call()
        .map_err(|e| e.to_string())?;
    let target = archive_path(&folder, name);
    let mut partial = target.as_os_str().to_owned();
    partial.push(".part");
    let partial = PathBuf::from(partial);
    let written = (|| -> io::Result<()> {
        let mut file = std::fs::File::create(&partial)?;
        io::copy(&mut response.body_mut().as_reader(), &mut file)?;
        file.flush()?;
        file.sync_all()?;
        std::fs::rename(&partial, &target)
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&partial);
        return Err(e.to_string());
    }
    Ok(target)
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, collections::VecDeque};

    use super::*;

    /// A request as the fake hub saw it: method, path, bearer, body.
    type Sent = (&'static str, String, Option<String>, Option<String>);

    /// A hub that answers from a list and keeps the method, path, bearer and body it was sent.
    #[derive(Default)]
    struct Fake {
        answers: RefCell<VecDeque<Response>>,
        sent: RefCell<Vec<Sent>>,
    }

    impl Fake {
        fn answering(answers: &[(u16, &str)]) -> Self {
            let fake = Self::default();
            for (status, body) in answers {
                fake.answers.borrow_mut().push_back(Response {
                    status: *status,
                    body: body.to_string(),
                });
            }
            fake
        }
    }

    impl Transport for Fake {
        fn send(&self, _hub: &str, request: &Request) -> Result<Response, String> {
            self.sent.borrow_mut().push((
                request.method,
                request.path.clone(),
                request.session.clone(),
                request.body.clone(),
            ));
            self.answers
                .borrow_mut()
                .pop_front()
                .ok_or_else(|| "connection refused".to_string())
        }
    }

    fn account() -> Account {
        Account {
            hub: "https://hub.example/".into(),
            username: "Alex".into(),
            session: "tok".into(),
        }
    }

    const ME: &str = r#"{"id":"7b1e5c2e-0000-4000-8000-000000000001","username":"Alex",
        "roles":["admin"],"realm_quota":1,"created_at":1790000000}"#;

    const VIEW: &str = r#"{"friends":[
            {"account":"a","name":"Ash","presence":{"state":"game","game":"bedwars","phase":"waiting"},"joinable":false,"level":4,"friends_for_secs":90000},
            {"account":"b","name":"Bo","presence":{"state":"lobby"},"joinable":true},
            {"account":"c","name":"Cy","presence":{"state":"offline","seen_secs":7200}},
            {"account":"d","name":"Di","presence":{"state":"somewhere_new"}},
            {"account":"e","name":"Ed","presence":{"state":"offline"}}
        ],
        "incoming":[{"player":{"account":"f","name":"Fay"},"sent_secs":600}],
        "outgoing":[{"player":{"account":"g","name":"Gus"},"sent_secs":9}],
        "invites":[],"invited":[],
        "blocked":[{"account":"h","name":"Hal"}],
        "settings":{"accept_requests":false,"appear_offline":true}}"#;

    const CLOUD: &str = r#"{"worlds":[{"id":"w1","name":"Home","size":2000000,
        "fingerprint":"ab","revision":3,"uploaded_at":1790000000,"device":"desk",
        "backup":{"size":1,"revision":2,"uploaded_at":1}}],"can_upload":true,
        "limits":{"max_world_bytes":1,"max_worlds":10,"max_total_bytes":4000000,"used_bytes":3000000}}"#;

    #[test]
    fn the_page_is_read_with_the_games_session_from_the_routes_of_the_game() {
        let hub = Fake::answering(&[
            (200, ME),
            (
                200,
                r#"{"coins":12,"played":30,"wins":7,"games":[],"xp":0}"#,
            ),
            (200, VIEW),
            (200, CLOUD),
        ]);
        let page = fetch(&hub, &account()).unwrap();
        assert_eq!(page.me.username, "Alex");
        assert!(page.me.staff());
        let record = page.record.unwrap();
        assert!(record.wins <= record.played);
        assert!(page.friends.unwrap().settings.appear_offline);
        let cloud = page.cloud.unwrap();
        assert!(cloud.worlds[0].backup.is_some());
        assert!(cloud.limits.used() > 0.0 && cloud.limits.used() < 1.0);
        for (method, path, bearer, _) in hub.sent.borrow().iter() {
            assert_eq!(*method, "GET");
            assert!(
                !path.starts_with("/v1/account/"),
                "{path}: the site's routes take a cookie"
            );
            assert_eq!(bearer.as_deref(), Some("tok"));
        }
    }

    #[test]
    fn a_session_the_hub_no_longer_knows_signs_out_and_a_part_that_fails_stays_in_its_place() {
        let gone =
            Fake::answering(&[(401, r#"{"error":"unauthorized","message":"Log in first."}"#)]);
        assert_eq!(fetch(&gone, &account()), Err(Problem::SignedOut));
        // a proxy's 401 without the hub's body is the same
        let bare = Fake::answering(&[(401, "")]);
        assert_eq!(fetch(&bare, &account()), Err(Problem::SignedOut));

        let partial = Fake::answering(&[(200, ME), (502, "<html>"), (200, VIEW)]);
        let page = fetch(&partial, &account()).unwrap();
        assert_eq!(page.record, Err(Failure::Unreachable));
        assert!(page.friends.is_ok());
        assert_eq!(page.cloud, Err(Failure::Unreachable), "no answer at all");

        let down = Fake::default();
        assert_eq!(
            fetch(&down, &account()),
            Err(Problem::Failed(Failure::Unreachable))
        );
    }

    #[test]
    fn a_moderator_or_a_host_is_not_offered_the_admin() {
        let me = |roles: &[&str]| Me {
            username: "A".into(),
            roles: roles.iter().map(|r| r.to_string()).collect(),
            created_at: 0,
        };
        assert!(me(&["admin", "host"]).staff());
        assert!(!me(&["host"]).staff());
        assert!(!me(&[]).staff());
    }

    #[test]
    fn friends_split_online_then_offline_in_the_hubs_order() {
        let view: FriendsView = serde_json::from_str(VIEW).unwrap();
        let (online, offline) = view.groups();
        assert_eq!(online.len() + offline.len(), view.friends.len());
        for friend in &online {
            assert_ne!(dot(friend), Dot::Offline);
        }
        for friend in &offline {
            assert_eq!(dot(friend), Dot::Offline);
        }
        let order = |group: &[&Friend]| {
            group
                .iter()
                .map(|f| view.friends.iter().position(|g| g == *f).unwrap())
                .collect::<Vec<_>>()
        };
        assert!(order(&online).is_sorted());
        assert!(order(&offline).is_sorted());
        assert_eq!(view.requests(), view.incoming.len() + view.outgoing.len());
    }

    #[test]
    fn a_friend_in_a_game_it_cannot_be_joined_in_is_busy() {
        let friend = |presence: &str, joinable| Friend {
            account: "a".into(),
            name: "A".into(),
            presence: serde_json::from_str(presence).unwrap(),
            joinable,
            level: None,
            friends_for_secs: 0,
        };
        let game = r#"{"state":"game","game":"floor"}"#;
        assert_eq!(dot(&friend(game, false)), Dot::Busy);
        assert_eq!(dot(&friend(game, true)), Dot::Online);
        assert_eq!(dot(&friend(r#"{"state":"menus"}"#, false)), Dot::Online);
        assert_eq!(dot(&friend(r#"{"state":"offline"}"#, false)), Dot::Offline);
    }

    #[test]
    fn every_action_goes_to_the_route_of_the_game_with_the_session() {
        let player = Player {
            account: "7b1e5c2e-0000-4000-8000-000000000002".into(),
            name: "Bo".into(),
        };
        let cases = [
            (Action::Accept(player.clone()), "POST", "/accept"),
            (
                Action::Decline(player.clone()),
                "DELETE",
                "/v1/friends/requests/",
            ),
            (
                Action::Cancel(player.clone()),
                "DELETE",
                "/v1/friends/requests/",
            ),
            (Action::Remove(player.clone()), "DELETE", "/v1/friends/"),
            (Action::Block(player.clone()), "PUT", "/v1/friends/blocks/"),
            (
                Action::Unblock(player.clone()),
                "DELETE",
                "/v1/friends/blocks/",
            ),
        ];
        for (action, method, part) in cases {
            let request = action.request("tok");
            assert_eq!(request.method, method, "{action:?}");
            assert!(request.path.contains(part), "{action:?}: {}", request.path);
            assert!(request.path.contains(&player.account), "{action:?}");
            assert_eq!(request.session.as_deref(), Some("tok"));
            assert!(action.about_friends());
        }
        // Declining one's request and cancelling one's own are the same call
        assert_eq!(
            Action::Decline(player.clone()).request("t").path,
            Action::Cancel(player.clone()).request("t").path
        );
        let delete = Action::DeleteWorld {
            id: "w1".into(),
            name: "Home".into(),
        };
        assert_eq!(delete.request("t").method, "DELETE");
        assert!(delete.request("t").path.ends_with("/v1/cloud/worlds/w1"));
        assert!(!delete.about_friends());
    }

    #[test]
    fn an_id_cannot_leave_its_segment_of_the_path() {
        let sneaky = Player {
            account: "../me?x=1".into(),
            name: "x".into(),
        };
        let path = Action::Remove(sneaky).request("t").path;
        assert!(!path.contains("..") && !path.contains('?'), "{path}");
    }

    #[test]
    fn a_request_and_the_settings_carry_their_body() {
        let hub = Fake::answering(&[(
            200,
            r#"{"outcome":"friends","player":{"account":"b","name":"Bo"}}"#,
        )]);
        let done = perform(&hub, &account(), &Action::SendRequest("  bo ".into())).unwrap();
        assert_eq!(done, Done::NowFriends("Bo".into()));
        let sent = hub.sent.borrow();
        assert_eq!(
            (sent[0].0, sent[0].1.as_str()),
            ("POST", "/v1/friends/requests")
        );
        let body: serde_json::Value = serde_json::from_str(sent[0].3.as_deref().unwrap()).unwrap();
        assert_eq!(body, serde_json::json!({"name": "bo"}));

        let settings = Settings {
            accept_requests: false,
            appear_offline: true,
        };
        let request = Action::Settings(settings).request("t");
        assert_eq!(request.method, "PUT");
        let back: Settings = serde_json::from_str(request.body.as_deref().unwrap()).unwrap();
        assert_eq!(back, settings);
    }

    #[test]
    fn a_refused_change_says_why_in_the_games_words() {
        let t = i18n::of(crate::config::Language::English);
        let refused = |code: &str| Failure::Refused {
            code: code.into(),
            message: "The hub's sentence.".into(),
        };
        let send = Action::SendRequest("Nobody".into());
        assert!(failure_text(t, &send, &refused("not_found"), "h").contains("Nobody"));
        assert_eq!(
            failure_text(t, &send, &refused("requests_closed"), "h"),
            t.requests_closed
        );
        assert_eq!(
            failure_text(t, &send, &refused("something_new"), "h"),
            "The hub's sentence."
        );
        let hub = Fake::answering(&[(409, r#"{"error":"not_friends","message":"Not friends."}"#)]);
        let player = Player {
            account: "b".into(),
            name: "Bo".into(),
        };
        let failure = perform(&hub, &account(), &Action::Remove(player)).unwrap_err();
        assert_eq!(
            failure,
            Failure::Refused {
                code: "not_friends".into(),
                message: "Not friends.".into()
            }
        );
    }

    #[test]
    fn every_presence_has_a_line_and_a_game_is_named_by_the_build() {
        let view: FriendsView = serde_json::from_str(VIEW).unwrap();
        for t in [
            crate::config::Language::English,
            crate::config::Language::French,
        ]
        .map(i18n::of)
        {
            for friend in &view.friends {
                let line = presence_line(t, &GameNames::default(), &friend.presence);
                assert!(!line.trim().is_empty(), "{:?}", friend.presence);
                assert!(!line.contains("{}"), "{line}");
            }
        }
        let bedwars = &view.friends[0].presence;
        // Without the build's names: its id with a capital, as the game falls back
        assert!(presence_line(
            i18n::of(crate::config::Language::English),
            &GameNames::default(),
            bedwars
        )
        .contains("Bedwars"));
    }

    #[test]
    fn the_skin_the_game_wears_is_read_from_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        let (folder, data) = (dir.path().join("game"), dir.path().join("data"));
        std::fs::create_dir_all(folder.join("skins")).unwrap();
        std::fs::create_dir_all(data.join("graphics/skins")).unwrap();
        let picture = |path: &Path, height: u32| {
            let mut image = image::RgbaImage::new(SKIN_SIDE, height);
            // the face, opaque
            for x in 8..16 {
                for y in 8..16 {
                    image.put_pixel(x, y, image::Rgba([200, 150, 100, 255]));
                }
            }
            image.save(path).unwrap();
        };
        picture(&data.join("graphics/skins/Wanderer.png"), 64);
        picture(&folder.join("skins/mine.png"), 32);

        // None chosen: the game's first
        let worn = skin(std::slice::from_ref(&folder), Some(&data)).unwrap();
        assert_eq!(worn.name, DEFAULT_SKIN);
        assert_eq!(worn.pixels.len(), 16 * 32 * 4); // hygiene: the front of a skin is 16 by 32 RGBA by definition
        assert_eq!(worn.pixels[(4 * 4) + 3], 255, "the face is drawn");

        std::fs::write(folder.join("skin.ron"), "Custom(\"mine.png\")").unwrap();
        let worn = skin(std::slice::from_ref(&folder), Some(&data)).unwrap();
        assert_eq!(worn.name, "mine.png");

        // A name that would leave its folder is not followed
        std::fs::write(folder.join("skin.ron"), "Custom(\"../../secret.png\")").unwrap();
        assert_eq!(
            skin(std::slice::from_ref(&folder), Some(&data)).map(|s| s.name),
            Some(DEFAULT_SKIN.to_string())
        );
        // A skin of the game without a build to read it from
        std::fs::write(folder.join("skin.ron"), "BuiltIn(\"Miner\")").unwrap();
        assert!(skin(std::slice::from_ref(&folder), None).is_none());
    }

    #[test]
    fn the_head_is_the_face_of_the_skin_under_its_hat() {
        let mut image = image::RgbaImage::new(SKIN_SIDE, SKIN_SIDE);
        let face = image::Rgba([200, 150, 100, 255]);
        let back = image::Rgba([10, 20, 30, 255]);
        let hat = image::Rgba([40, 90, 220, 255]);
        for y in 8..16 {
            for x in 8..16 {
                image.put_pixel(x, y, face);
            }
            // The back of the head, beside the face, must not show
            for x in 24..32 {
                image.put_pixel(x, y, back);
            }
        }
        // One opaque pixel of the hat, and one half see-through
        image.put_pixel(40 + 2, 8 + 3, hat);
        image.put_pixel(40 + 5, 8 + 6, image::Rgba([255, 255, 255, 128]));
        let skin = SkinFront {
            name: "test".into(),
            pixels: front(&image).unwrap(),
        };
        let head = skin.head();
        assert_eq!(head.len(), HEAD * HEAD * 4);
        let pixel = |x: usize, y: usize| &head[(y * HEAD + x) * 4..(y * HEAD + x) * 4 + 4];
        assert_eq!(pixel(0, 0), face.0, "the face fills the head");
        assert_eq!(pixel(7, 7), face.0);
        assert_eq!(pixel(2, 3), hat.0, "the hat covers the face");
        let mixed = pixel(5, 6);
        assert_eq!(mixed[3], 255, "the face shows through the hat");
        assert!(
            mixed[0] > face.0[0] && mixed[2] > face.0[2],
            "lighter, not replaced"
        );
        assert!(mixed[0] < 255, "nor the hat's colour alone");
        assert!(
            !head.chunks(4).any(|p| p == back.0),
            "never the back of the head"
        );
    }

    #[test]
    fn without_a_build_the_head_is_the_default_skin_and_a_lost_choice_gives_none() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("game");
        std::fs::create_dir_all(&folder).unwrap();
        // Nothing chosen, no build on the disk: the skin the launcher carries
        let worn = skin(std::slice::from_ref(&folder), None).unwrap();
        assert_eq!(worn.name, DEFAULT_SKIN);
        assert!(worn.head().chunks(4).all(|p| p[3] == 255), "a full face");
        // A picture that does not read is no skin, never a crash
        std::fs::create_dir_all(folder.join("skins")).unwrap();
        std::fs::write(folder.join("skins/broken.png"), b"not a png").unwrap();
        std::fs::write(folder.join("skin.ron"), "Custom(\"broken.png\")").unwrap();
        assert!(skin(std::slice::from_ref(&folder), None).is_none());
        // Nor one of the wrong size
        image::RgbaImage::new(30, 30)
            .save(folder.join("skins/small.png"))
            .unwrap();
        std::fs::write(folder.join("skin.ron"), "Custom(\"small.png\")").unwrap();
        assert!(skin(std::slice::from_ref(&folder), None).is_none());
    }

    #[test]
    fn a_downloaded_world_never_replaces_a_file_nor_leaves_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        let first = archive_path(dir.path(), "My world");
        assert_eq!(first.parent(), Some(dir.path()));
        std::fs::write(&first, "x").unwrap();
        let second = archive_path(dir.path(), "My world");
        assert_ne!(first, second);
        assert!(!second.exists());
        for name in ["../escape", "a/b\\c", "..", ""] {
            let path = archive_path(dir.path(), name);
            assert_eq!(path.parent(), Some(dir.path()), "{name}");
        }
    }

    #[test]
    fn the_downloads_folder_follows_the_xdg_user_dirs() {
        let home = Path::new("/home/a");
        assert_eq!(
            user_dirs_download("# c\nXDG_DOWNLOAD_DIR=\"$HOME/Téléchargements\"\n", home),
            Some(home.join("Téléchargements"))
        );
        assert_eq!(
            user_dirs_download("XDG_DOWNLOAD_DIR=\"/data/dl\"", home),
            Some(PathBuf::from("/data/dl"))
        );
        assert_eq!(user_dirs_download("XDG_MUSIC_DIR=\"$HOME/M\"", home), None);
    }
}
