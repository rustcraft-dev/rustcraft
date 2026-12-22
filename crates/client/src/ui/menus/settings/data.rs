//! The Data tab of the settings: what the game sends to the hub, each with a switch that shows
//! whether it goes from this device. The account page of the website gives the value a device
//! starts with, and a device may be set apart from it (`rc_telemetry::consent`). The performance
//! and crash data first, then the reports of `/claude`, each with a line that says what goes now
//! and why, and a note that says what it is; then the way to see what was sent. There is no way
//! to erase what was sent from here: the hub keeps it for a time, and deleting the account erases
//! it.

use crate::i18n::tr;
use bevy::{
    prelude::*,
    ui::InteractionDisabled,
    ui_widgets::{observe, Activate},
};
use rc_telemetry::consent::{Consent, Topic};
use shared::GameFolderPaths;

use super::interface::spawn_row;
use crate::account::Account;
use crate::perf_report::telemetry::consent::{account_id, TelemetryConsent};
use crate::ui::theme;
use crate::ui::widgets::button::{button, ButtonVariant};
use crate::ui::widgets::list::spawn_scroll_page;
use crate::ui::widgets::slider::LABEL_WIDTH;
use crate::ui::widgets::switch::{spawn_switch, Switch, SwitchChange};
use crate::web::IS_WEB;

/// The switch of what is sent.
#[derive(Component)]
pub struct SentSwitch(pub Topic);

/// The line under a switch that says what goes now, and why (`show_states`).
#[derive(Component)]
pub struct SentState(pub Topic);

fn label(topic: Topic) -> &'static str {
    match topic {
        Topic::Performance => tr("data.perf"),
        Topic::Claude => tr("data.claude"),
    }
}

fn note(topic: Topic) -> &'static str {
    match topic {
        Topic::Performance => tr("data.perf.note"),
        Topic::Claude => tr("data.claude.note"),
    }
}

/// Whether the switch of `topic` can be flipped: the reports of `/claude` never go logged out.
fn can_set(topic: Topic, account: Option<&str>) -> bool {
    topic == Topic::Performance || account.is_some()
}

/// What the line under the switch of `topic` says, as the device was set and the account said.
pub fn state_key(topic: Topic, consent: &Consent, account: Option<&str>) -> &'static str {
    if !can_set(topic, account) {
        return "data.state.no_account";
    }
    let on = consent.sends(topic, account);
    if account.is_none() {
        return if on {
            "data.state.on"
        } else {
            "data.state.off"
        };
    }
    match (on, consent.set_apart(topic, account).is_some()) {
        (true, false) => "data.state.account_on",
        (false, false) => "data.state.account_off",
        (true, true) => "data.state.device_on",
        (false, true) => "data.state.device_off",
    }
}

fn note_font() -> TextFont {
    crate::ui::fonts::text_font(theme::font_s())
}

fn note_node() -> Node {
    Node {
        margin: UiRect::left(px(LABEL_WIDTH + theme::space_m())),
        ..default()
    }
}

/// Spawns the switches of what is sent, each with its line and its note, then the way to see what
/// was sent, under `panel_of_tab`.
pub fn spawn_data_tab(
    commands: &mut Commands,
    panel_of_tab: Entity,
    (consent, account): (Option<&TelemetryConsent>, Option<&Account>),
    font: Handle<Font>,
) {
    let (frame, panel) = spawn_scroll_page(commands, theme::space_xl());
    commands.entity(frame).insert(ChildOf(panel_of_tab));
    let consent = consent.map(|consent| consent.0.clone()).unwrap_or_default();
    let account = account.and_then(account_id);
    for topic in [Topic::Performance, Topic::Claude] {
        let column = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(theme::space_s()),
                    ..default()
                },
                ChildOf(panel),
            ))
            .id();
        let row = spawn_row(commands, column, label(topic), &font);
        commands.entity(row).with_children(|parent| {
            let on = consent.sends(topic, account.as_deref());
            let disabled = !can_set(topic, account.as_deref());
            let switch = spawn_switch(parent, label(topic), on, disabled);
            parent
                .commands()
                .entity(switch)
                .insert(SentSwitch(topic))
                .observe(set_sent);
        });
        commands.spawn((
            SentState(topic),
            Text::new(tr(state_key(topic, &consent, account.as_deref()))),
            note_font(),
            TextColor(theme::text()),
            note_node(),
            ChildOf(column),
        ));
        commands.spawn((
            Text::new(note(topic)),
            note_font(),
            TextColor(theme::muted()),
            note_node(),
            ChildOf(column),
        ));
    }
    // a page keeps no folder to open
    if IS_WEB {
        return;
    }
    let row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(theme::space_s()),
                margin: UiRect::left(px(LABEL_WIDTH + theme::space_m())),
                ..default()
            },
            ChildOf(panel),
        ))
        .id();
    commands.spawn((
        Node {
            justify_content: JustifyContent::FlexStart,
            ..default()
        },
        ChildOf(row),
        children![(
            button(tr("data.see_sent"), ButtonVariant::Default, font.clone()),
            observe(open_sent),
        )],
    ));
    commands.spawn((
        Text::new(tr("data.see_sent.note")),
        note_font(),
        TextColor(theme::muted()),
        ChildOf(row),
    ));
}

/// Applies and saves whether this device sends what the switch flipped is for. The performance is
/// measured, for the report on the PC and for the hub, or no longer, at once
/// (`telemetry::consent`); the reports of `/claude` read it at their next turn
/// (`perf_report::telemetry::claude`).
fn set_sent(
    change: On<SwitchChange>,
    switches: Query<&SentSwitch>,
    mut consent: ResMut<TelemetryConsent>,
    account: Option<Res<Account>>,
    paths: Res<GameFolderPaths>,
) {
    if let Ok(switch) = switches.get(change.entity) {
        let account = account.as_deref().unwrap_or(&Account::LoggedOut);
        consent.set(switch.0, change.value, account, &paths);
    }
}

/// Keeps the switches and the lines under them up to date with what was set and the account,
/// which may answer or change while the tab is open.
pub(super) fn show_states(
    consent: Option<Res<TelemetryConsent>>,
    account: Option<Res<Account>>,
    mut switches: Query<(Entity, &SentSwitch, &mut Switch, Has<InteractionDisabled>)>,
    mut states: Query<(&SentState, &mut Text)>,
    mut commands: Commands,
) {
    let consent = consent.map(|consent| consent.0.clone()).unwrap_or_default();
    let account = account.as_deref().and_then(account_id);
    let account = account.as_deref();
    for (entity, topic, mut switch, disabled) in &mut switches {
        let on = consent.sends(topic.0, account);
        if switch.value != on {
            switch.value = on;
        }
        let can_set = can_set(topic.0, account);
        if can_set && disabled {
            commands.entity(entity).remove::<InteractionDisabled>();
        } else if !can_set && !disabled {
            commands.entity(entity).insert(InteractionDisabled);
        }
    }
    for (state, mut text) in &mut states {
        let says = tr(state_key(state.0, &consent, account));
        if text.0 != says {
            text.0 = says.to_string();
        }
    }
}

/// Opens the folder of the last Claude report sent, `agent/sent/`, made when there is none yet.
fn open_sent(_: On<Activate>, paths: Res<GameFolderPaths>) {
    // a page keeps no folder, and has no black box to send (`rc_telemetry::claude`)
    #[cfg(target_arch = "wasm32")]
    let _ = paths;
    #[cfg(not(target_arch = "wasm32"))]
    open_folder(&paths);
}

#[cfg(not(target_arch = "wasm32"))]
fn open_folder(paths: &GameFolderPaths) {
    let folder = paths
        .game_folder_path
        .join(rc_telemetry::claude::AGENT_DIR)
        .join(rc_telemetry::claude::SENT_DIR);
    if let Err(error) = std::fs::create_dir_all(&folder) {
        warn!("Cannot make {}: {error}", folder.display());
        return;
    }
    #[cfg(not(target_os = "android"))]
    if let Err(error) = opener::open(&folder) {
        warn!("Cannot open {}: {error}", folder.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rc_telemetry::consent::AccountSays;

    fn says(on: bool) -> Option<AccountSays> {
        Some(AccountSays {
            account: "a".into(),
            on,
        })
    }

    #[test]
    fn the_line_says_what_the_switch_shows_and_whether_the_device_follows_its_account() {
        let a = Some("a");
        for topic in [Topic::Performance, Topic::Claude] {
            for on in [false, true] {
                let mut consent = Consent {
                    account: says(on),
                    claude_account: says(on),
                    ..Default::default()
                };
                let follows = state_key(topic, &consent, a);
                consent.set(topic, !on, a);
                let apart = state_key(topic, &consent, a);
                let expected = if on {
                    ("data.state.account_on", "data.state.device_off")
                } else {
                    ("data.state.account_off", "data.state.device_on")
                };
                assert_eq!((follows, apart), expected);
            }
        }
    }

    #[test]
    fn logged_out_the_performance_can_be_set_and_the_claude_reports_cannot() {
        let mut consent = Consent::default();
        assert!(can_set(Topic::Performance, None) && !can_set(Topic::Claude, None));
        assert_eq!(
            state_key(Topic::Performance, &consent, None),
            "data.state.off"
        );
        consent.set(Topic::Performance, true, None);
        assert_eq!(
            state_key(Topic::Performance, &consent, None),
            "data.state.on"
        );
        assert_eq!(
            state_key(Topic::Claude, &consent, None),
            "data.state.no_account"
        );
    }

    #[test]
    fn every_line_and_note_of_the_tab_has_its_english_text() {
        let keys = [
            "data.perf",
            "data.perf.note",
            "data.claude",
            "data.claude.note",
            "data.see_sent",
            "data.see_sent.note",
            "data.state.off",
            "data.state.on",
            "data.state.no_account",
            "data.state.account_on",
            "data.state.account_off",
            "data.state.device_on",
            "data.state.device_off",
            "settings.tab.data",
        ];
        for key in keys {
            assert!(crate::i18n::tr_known(key).is_some(), "{key}");
        }
    }
}
