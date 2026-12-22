//! Whether the game sends its telemetry: what the player set on this device, else what their
//! account says, set on the website (`rc_telemetry::consent`). The game asks the hub what the account
//! says when it starts, when another account logs in, then every few minutes. The answer goes to
//! `GraphicsSettings::perf_data`, which everything that measures and sends follows. A browser page
//! measures nothing: there the answer says whether the page sends the hub its crashes
//! (`web::report_crashes`).

use bevy::prelude::*;
use rc_telemetry::consent::{AccountSays, Consent, Topic};
use shared::GameFolderPaths;
use uuid::Uuid;
use web_time::{Duration, Instant};

use crate::account::{hub::HubClient, Account};
use crate::network::status::InFlight;
use crate::world::GraphicsSettings;
use crate::world::VideoCeiling;

/// How often the game asks what the account says.
const ASK_EVERY: Duration = Duration::from_secs(5 * 60);

/// What the player and their account said, as `telemetry.json` keeps it.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq, Deref)]
pub struct TelemetryConsent(pub Consent);

/// In the tests: the game does not ask the hub, whose requests are only those of the test.
#[derive(Resource)]
pub struct NoAccountAsked;

/// What an account said of each consent: none for one its hub does not tell.
#[derive(Clone, Debug, PartialEq)]
struct Heard {
    performance: Option<AccountSays>,
    claude: Option<AccountSays>,
}

/// The answer waited for, with the account it is about.
#[derive(Resource, Default)]
struct Asking {
    last: Option<Instant>,
    answer: Option<InFlight<Option<Heard>>>,
}

pub fn plugin(app: &mut App) {
    let legacy = (app.world().get_resource::<GraphicsSettings>()).is_some_and(|g| g.perf_data);
    let consent = (app.world().get_resource::<GameFolderPaths>())
        .map(|paths| load(paths, legacy))
        .unwrap_or_default();
    app.insert_resource(TelemetryConsent(consent))
        .init_resource::<Asking>()
        .add_systems(
            Update,
            (
                ask_account.run_if(
                    resource_exists::<Account>.and_then(not(resource_exists::<NoAccountAsked>)),
                ),
                apply.run_if(
                    resource_exists::<Account>
                        .and_then(resource_exists::<VideoCeiling>)
                        .and_then(
                            resource_changed::<TelemetryConsent>
                                .or_else(resource_changed::<Account>),
                        ),
                ),
            )
                .chain(),
        );
}

#[cfg(not(target_arch = "wasm32"))]
fn load(paths: &GameFolderPaths, legacy: bool) -> Consent {
    Consent::of_game(&paths.game_folder_path, legacy)
}

/// What the storage of the page keeps.
#[cfg(target_arch = "wasm32")]
fn load(paths: &GameFolderPaths, _: bool) -> Consent {
    let path = paths.game_folder_path.join(rc_telemetry::consent::FILE);
    crate::storage::read_to_string(&path)
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// The account logged in, as `telemetry.json` names it.
pub fn account_id(account: &Account) -> Option<String> {
    match account {
        Account::LoggedIn(file) => Some(file.account.to_string()),
        Account::LoggedOut => None,
    }
}

impl TelemetryConsent {
    /// Keeps what the player set on this device for `topic`, logged in as `account` or not.
    pub fn set(&mut self, topic: Topic, on: bool, account: &Account, paths: &GameFolderPaths) {
        self.0.set(topic, on, account_id(account).as_deref());
        self.save(paths);
    }

    fn save(&self, paths: &GameFolderPaths) {
        #[cfg(not(target_arch = "wasm32"))]
        let saved = self.0.save(&paths.game_folder_path);
        #[cfg(target_arch = "wasm32")]
        let saved = crate::storage::write(
            &paths.game_folder_path.join(rc_telemetry::consent::FILE),
            serde_json::to_vec(&self.0).unwrap_or_default(),
        );
        if let Err(error) = saved {
            warn!("Telemetry: the choice could not be kept: {error}");
        }
    }
}

fn ask_account(
    mut asking: ResMut<Asking>,
    mut consent: ResMut<TelemetryConsent>,
    account: Res<Account>,
    paths: Res<GameFolderPaths>,
    mut asked: Local<Option<Uuid>>,
) {
    if let Some(answer) = asking.answer.as_ref().and_then(InFlight::take) {
        asking.answer = None;
        // one that does not answer, or is older than this, changes nothing
        let Heard {
            performance,
            claude,
        } = answer.unwrap_or(Heard {
            performance: None,
            claude: None,
        });
        let mut changed = false;
        if let Some(says) = performance.filter(|says| consent.account.as_ref() != Some(says)) {
            info!(
                "Telemetry: the account has it {}",
                if says.on { "on" } else { "off" }
            );
            consent.0.account = Some(says);
            changed = true;
        }
        if let Some(says) = claude.filter(|says| consent.claude_account.as_ref() != Some(says)) {
            info!(
                "Telemetry: the account has its Claude reports {}",
                if says.on { "on" } else { "off" }
            );
            consent.0.claude_account = Some(says);
            changed = true;
        }
        // a device set to what its account now says follows it again
        let id = account_id(&account);
        let mut settled = consent.0.clone();
        if settled.settle(id.as_deref()) {
            consent.0 = settled;
            changed = true;
        }
        if changed {
            consent.save(&paths);
        }
    }
    let Account::LoggedIn(file) = &*account else {
        *asked = None;
        return;
    };
    // the account changes with each certificate too: only another one is asked about at once
    let due = asking.last.is_none_or(|last| last.elapsed() >= ASK_EVERY);
    if !due && *asked == Some(file.account) {
        return;
    }
    *asked = Some(file.account);
    asking.last = Some(Instant::now());
    let (client, session, id) = (
        HubClient::new(&file.hub),
        file.session.clone(),
        file.account,
    );
    asking.answer = Some(InFlight::spawn_async(None, async move {
        let me = client.me(&session).await.ok()?;
        let says = |on: Option<bool>| {
            on.map(|on| AccountSays {
                account: id.to_string(),
                on,
            })
        };
        Some(Heard {
            performance: says(me.telemetry),
            claude: says(me.claude_reports),
        })
    }));
}

/// Turns the measures on or off as the player and the account say.
#[cfg(not(target_arch = "wasm32"))]
fn apply(consent: Res<TelemetryConsent>, account: Res<Account>, mut ceiling: ResMut<VideoCeiling>) {
    let on = consent.on(account_id(&account).as_deref());
    if ceiling.graphics.perf_data != on {
        ceiling.graphics.perf_data = on;
    }
}

/// Tells the page whether to send its crashes, and as whom.
#[cfg(target_arch = "wasm32")]
fn apply(
    consent: Res<TelemetryConsent>,
    account: Res<Account>,
    hub: Option<Res<crate::account::HubUrl>>,
) {
    let on = consent.on(account_id(&account).as_deref());
    crate::web::report_crashes(
        hub.filter(|_| on)
            .map(|hub| super::hub_link(&hub, &account)),
    );
}
