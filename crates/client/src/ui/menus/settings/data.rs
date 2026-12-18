//! The Data tab of the settings: what the game sends to the hub, each on the player's choice,
//! *My account* (what the account page of the website says), *On* or *Off*. The performance and
//! crash data first, then the reports of `/claude`, each with a line that says what goes now and
//! a note that says what it is; then the way to see what was sent. There is no way to erase
//! what was sent from here: the hub keeps it for a time, and deleting the account erases it.

use crate::i18n::tr;
use bevy::{
    prelude::*,
    ui_widgets::{observe, Activate},
};
use rc_telemetry::consent::{Choice, Consent};
use shared::GameFolderPaths;

use super::interface::spawn_row;
use crate::account::Account;
use crate::perf_report::telemetry::consent::{account_id, TelemetryConsent};
use crate::ui::theme;
use crate::ui::widgets::button::{button, ButtonVariant};
use crate::ui::widgets::list::spawn_scroll_page;
use crate::ui::widgets::segmented::{spawn_segmented, SegmentChange, Segmented};
use crate::ui::widgets::slider::LABEL_WIDTH;
use crate::web::IS_WEB;

/// What the game sends, each with its choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// The performance data, the log and the crashes.
    Performance,
    /// The reports of `/claude`.
    Claude,
}

/// The line under a choice that says what goes now (`show_states`).
#[derive(Component)]
pub struct SentState(pub Sent);

/// The choices, in the order of their control.
const CHOICES: [Choice; 3] = [Choice::Account, Choice::On, Choice::Off];

impl Sent {
    fn label(self) -> &'static str {
        match self {
            Sent::Performance => tr("data.perf"),
            Sent::Claude => tr("data.claude"),
        }
    }

    fn note(self) -> &'static str {
        match self {
            Sent::Performance => tr("data.perf.note"),
            Sent::Claude => tr("data.claude.note"),
        }
    }

    fn choice(self, consent: &Consent) -> Choice {
        match self {
            Sent::Performance => consent.choice,
            Sent::Claude => consent.claude,
        }
    }
}

/// What the line under the choice of `sent` says, as the player chose and the account said.
pub fn state_key(sent: Sent, consent: &Consent, account: Option<&str>) -> &'static str {
    // the reports of `/claude` never go logged out; the performance data does, when asked
    let needs_account = sent == Sent::Claude || sent.choice(consent) == Choice::Account;
    match sent.choice(consent) {
        Choice::Off => "data.state.off",
        _ if account.is_none() && needs_account => "data.state.no_account",
        Choice::On => "data.state.on",
        Choice::Account => {
            let on = match sent {
                Sent::Performance => consent.account_on(account),
                Sent::Claude => consent.claude_account_on(account),
            };
            if on {
                "data.state.account_on"
            } else {
                "data.state.account_off"
            }
        }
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

/// Spawns the choices of what is sent, each with its line and its note, then the way to see what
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
    for sent in [Sent::Performance, Sent::Claude] {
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
        let row = spawn_row(commands, column, sent.label(), &font);
        let segmented = Segmented {
            label: sent.label(),
            options: &[tr("data.account"), tr("common.on"), tr("common.off")],
            selected: CHOICES
                .iter()
                .position(|c| *c == sent.choice(&consent))
                .unwrap_or(0),
        };
        let group = spawn_segmented(commands, &segmented, font.clone());
        let mut control = commands.entity(group);
        control.insert(ChildOf(row));
        match sent {
            Sent::Performance => control.observe(choose_perf_data),
            Sent::Claude => control.observe(choose_claude_reports),
        };
        commands.spawn((
            SentState(sent),
            Text::new(tr(state_key(sent, &consent, account.as_deref()))),
            note_font(),
            TextColor(theme::text()),
            note_node(),
            ChildOf(column),
        ));
        commands.spawn((
            Text::new(sent.note()),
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

/// Applies and saves whether the game measures its performance, for the report on the PC and
/// for the hub (`perf_report`, `perf_report::telemetry`): both start or stop at once
/// (`telemetry::consent`).
fn choose_perf_data(
    change: On<SegmentChange>,
    mut consent: ResMut<TelemetryConsent>,
    paths: Res<GameFolderPaths>,
) {
    consent.choose(CHOICES[change.index], &paths);
}

/// Applies and saves whether the game sends the reports of `/claude`
/// (`perf_report::telemetry::claude`), which reads the choice at its next turn.
fn choose_claude_reports(
    change: On<SegmentChange>,
    mut consent: ResMut<TelemetryConsent>,
    paths: Res<GameFolderPaths>,
) {
    consent.choose_claude(CHOICES[change.index], &paths);
}

/// Keeps the lines under the choices up to date with the choices and the account.
pub(super) fn show_states(
    consent: Option<Res<TelemetryConsent>>,
    account: Option<Res<Account>>,
    mut states: Query<(&SentState, &mut Text)>,
) {
    let consent = consent.map(|consent| consent.0.clone()).unwrap_or_default();
    let account = account.as_deref().and_then(account_id);
    for (state, mut text) in &mut states {
        let says = tr(state_key(state.0, &consent, account.as_deref()));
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
    fn the_line_says_nothing_goes_without_a_yes_and_claude_never_logged_out() {
        let default = Consent::default();
        for sent in [Sent::Performance, Sent::Claude] {
            assert_eq!(
                state_key(sent, &default, Some("a")),
                "data.state.account_off"
            );
            assert_eq!(state_key(sent, &default, None), "data.state.no_account");
        }
        let on = Consent {
            choice: Choice::On,
            claude: Choice::On,
            ..Default::default()
        };
        assert_eq!(state_key(Sent::Performance, &on, None), "data.state.on");
        assert_eq!(state_key(Sent::Claude, &on, None), "data.state.no_account");
        assert_eq!(state_key(Sent::Claude, &on, Some("a")), "data.state.on");
        let heard = Consent {
            account: says(true),
            claude_account: says(false),
            ..Default::default()
        };
        assert_eq!(
            state_key(Sent::Performance, &heard, Some("a")),
            "data.state.account_on"
        );
        assert_eq!(
            state_key(Sent::Claude, &heard, Some("a")),
            "data.state.account_off"
        );
    }

    #[test]
    fn every_line_and_note_of_the_tab_has_its_english_text() {
        let keys = [
            "data.perf",
            "data.perf.note",
            "data.claude",
            "data.claude.note",
            "data.account",
            "data.see_sent",
            "data.see_sent.note",
            "data.state.off",
            "data.state.on",
            "data.state.no_account",
            "data.state.account_on",
            "data.state.account_off",
            "settings.tab.data",
        ];
        for key in keys {
            assert!(crate::i18n::tr_known(key).is_some(), "{key}");
        }
    }
}
