//! The friends of the host in the drawer of the threads (`ClaudeNews::Friends`), on a world
//! opened to friends: each one with what they used of their quota, and a button that gives them
//! the next right (none, read, propose, build, then none again), sent as `ClaudeOrder::Friend`.
//! The server tells the host alone of them, and changes a right for the host alone.

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::ui_widgets::{observe, Activate};
use bevy_renet::RenetClient;
use shared::claude::{ClaudeOrder, FriendAccess, FriendRight};

use super::threads::ClaudeThreads;
use super::{send_order, spawn_cut, text};
use crate::i18n::{tr, trf};
use crate::ui::assets::FONT_PATH;
use crate::ui::theme;
use crate::ui::widgets::button::{small_button, ButtonVariant};

/// The friends in the list of the threads, hidden while there is none.
#[derive(Component, Default)]
pub struct FriendsSection {
    /// The friends it shows.
    shown: Vec<FriendAccess>,
}

/// The button that gives the friend it names the next right.
#[derive(Component)]
pub struct RightButton(pub String);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (ask_friends, fill_friends)
            .chain()
            .after(super::panel::show_panel)
            .run_if(any_with_component::<FriendsSection>),
    );
}

/// The right after `right`, back to none after the last.
pub fn next_right(right: FriendRight) -> FriendRight {
    match right {
        FriendRight::None => FriendRight::Read,
        FriendRight::Read => FriendRight::Propose,
        FriendRight::Propose => FriendRight::Build,
        FriendRight::Build => FriendRight::None,
    }
}

fn right_key(right: FriendRight) -> &'static str {
    match right {
        FriendRight::None => "claude.friends.right.none",
        FriendRight::Read => "claude.friends.right.read",
        FriendRight::Propose => "claude.friends.right.propose",
        FriendRight::Build => "claude.friends.right.build",
    }
}

/// Spawns the section of the friends in `panel`, empty until the server tells them.
pub(super) fn spawn_friends(commands: &mut Commands, panel: Entity) {
    commands.spawn((
        FriendsSection::default(),
        Name::new("claude friends"),
        Node {
            display: Display::None,
            flex_direction: FlexDirection::Column,
            row_gap: px(theme::space_xs()),
            flex_shrink: 0.0,
            ..default()
        },
        ChildOf(panel),
    ));
}

/// Asks the server for the friends as a section opens.
fn ask_friends(added: Query<(), Added<FriendsSection>>, mut client: Option<ResMut<RenetClient>>) {
    if !added.is_empty() {
        send_order(client.as_deref_mut(), &ClaudeOrder::ShowFriends);
    }
}

/// Shows in each section the friends as the server told them last; the button that had the
/// focus keeps it.
fn fill_friends(
    threads: Res<ClaudeThreads>,
    mut sections: Query<(Entity, &mut FriendsSection, &mut Node)>,
    buttons: Query<&RightButton>,
    mut focus: ResMut<InputFocus>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    for (section, mut friends, mut node) in &mut sections {
        if friends.shown == threads.friends {
            continue;
        }
        friends.shown.clone_from(&threads.friends);
        let focused = focus
            .get()
            .and_then(|entity| buttons.get(entity).ok())
            .map(|button| button.0.clone());
        commands.entity(section).despawn_related::<Children>();
        node.display = if friends.shown.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        let font: Handle<Font> = assets.load(FONT_PATH);
        commands.spawn((
            text(
                tr("claude.friends.title"),
                font.clone(),
                theme::font_m(),
                theme::text(),
            ),
            ChildOf(section),
        ));
        for friend in &friends.shown {
            let row = commands
                .spawn((
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: px(theme::space_s()),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    ChildOf(section),
                ))
                .id();
            let column = commands
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        min_width: px(0),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    ChildOf(row),
                ))
                .id();
            let name = match friend.here {
                true => friend.name.clone(),
                false => format!("{} · {}", friend.name, tr("claude.friends.away")),
            };
            spawn_cut(
                &mut commands,
                column,
                &name,
                (&font, theme::font_s(), theme::text()),
            );
            let used = trf(
                "claude.friends.used",
                &[
                    ("messages", &friend.messages_this_hour),
                    ("most", &friend.quota.messages_per_hour),
                    ("spent", &format!("{:.2}", friend.usd_today)),
                    ("budget", &format!("{:.2}", friend.quota.usd_per_day)),
                ],
            );
            spawn_cut(
                &mut commands,
                column,
                &used,
                (&font, theme::font_s(), theme::muted()),
            );
            let button = small_button(
                &mut commands,
                tr(right_key(friend.right)),
                ButtonVariant::Default,
                &font,
            );
            let (name, right, quota) = (friend.name.clone(), friend.right, friend.quota);
            commands.entity(button).insert((
                RightButton(name.clone()),
                ChildOf(row),
                observe(
                    move |_: On<Activate>, mut client: Option<ResMut<RenetClient>>| {
                        let order = ClaudeOrder::Friend {
                            name: name.clone(),
                            right: next_right(right),
                            quota,
                        };
                        send_order(client.as_deref_mut(), &order);
                    },
                ),
            ));
            if focused.as_deref() == Some(friend.name.as_str()) {
                focus.set(button, FocusCause::Navigated);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: the button never came back to no right, or skipped one, so that the host
    /// could not take a right back.
    #[test]
    fn the_button_goes_through_every_right_and_back_to_none() {
        let mut right = FriendRight::None;
        let mut seen = vec![right];
        loop {
            right = next_right(right);
            if right == FriendRight::None {
                break;
            }
            assert!(right > *seen.last().unwrap(), "{right:?} after {seen:?}");
            seen.push(right);
        }
        assert_eq!(seen.last(), Some(&FriendRight::Build));
    }
}
