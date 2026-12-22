//! The threads of Claude (`ui::hud::claude`), as the server tells them: each thread at work has
//! its badge, and a click on it opens the thread in the drawer; the key of the threads opens
//! their list, where Claude comes first, and from which a thread is chosen and Escape leads out
//! step by step. Claude may also hold the hand of the player (`pilot`). Saved with
//! `UI_SNAPSHOTS=1` as `claude_badges`, `claude_list`, `claude_thread` and `claude_piloting`.
//!
//! No message is written here: the integrated server would hand it to the Claude Code of the
//! computer. `crates/server/tests/agent_bridge.rs` covers what becomes of one.

use accesskit::Role;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use shared::claude::{
    Activity, ActivityKind, ClaudeNews, PlanStep, ThreadHead, ThreadId, ThreadLine, ThreadState,
    MAIN_THREAD,
};
use shared::features::FeatureCodec;

use super::game::enter_world;
use super::harness::{Harness, SCREEN, SERVER};
use super::locator::Locator as L;
use super::seed::GameFolder;
use crate::network::IncomingFeatureMessage;
use crate::player::CurrentPlayerMarker;
use crate::ui::hud::claude::badges::ClaudeBadge;
use crate::ui::hud::claude::builders::{BuilderBeam, ClaudeBuilder};
use crate::ui::hud::claude::button::ClaudeButton;
use crate::ui::hud::claude::gallery::{LookThumb, PictureView};
use crate::ui::hud::claude::marks::SiteMark;
use crate::ui::hud::claude::notices::AgentEndedToast;
use crate::ui::hud::claude::panel::{ClaudePanel, MessageField, StopThread, ThreadCard};
use crate::ui::hud::claude::pilot::{ClaudePilot, PilotBanner};
use crate::ui::hud::claude::plan::{PlanRow, PlanView};
use crate::ui::hud::claude::quest::{GhostBlock, QuestCard, QuestStep};
use crate::ui::hud::claude::scene::ClaudeSpark;
use crate::ui::hud::claude::threads::View;
use crate::ui::hud::claude::transcript::{CallRow, Transcript};
use crate::ui::menus::pause::PauseMenu;
use crate::ui::settings::{ClaudeInWorldChoice, InterfaceSettings};
use crate::ui::widgets::drawer::Drawer;
use crate::ui::widgets::friends_button::FriendsButton;

fn tell(h: &mut Harness, news: impl IntoIterator<Item = ClaudeNews>) {
    for news in news {
        let message = IncomingFeatureMessage(news.encode().unwrap());
        h.world_mut().write_message(message);
    }
}

fn head(id: ThreadId, title: &str, state: ThreadState) -> ClaudeNews {
    ClaudeNews::Thread(ThreadHead {
        id,
        title: title.into(),
        state,
    })
}

fn step(text: &str, agent: Option<ThreadId>) -> PlanStep {
    PlanStep {
        text: text.into(),
        agent,
        state: None,
    }
}

fn line(thread: ThreadId, line: ThreadLine) -> ClaudeNews {
    ClaudeNews::Line { thread, line }
}

fn called(thread: ThreadId, tool: &str, detail: &str) -> ClaudeNews {
    let (tool, detail) = (tool.into(), detail.into());
    line(thread, ThreadLine::Called { tool, detail })
}

/// Whether the last line of the transcript shown is in the window of its list, as it scrolled.
fn last_line_shows(h: &mut Harness) -> bool {
    let list = h.get(&L::marker::<Transcript>());
    let w = h.world();
    let rect = |entity: Entity| {
        let size = w.get::<ComputedNode>(entity).unwrap().size();
        let centre = w.get::<UiGlobalTransform>(entity).unwrap().translation;
        Rect::from_center_size(centre, size)
    };
    let last = w.get::<Children>(list).and_then(|lines| lines.last());
    last.is_some_and(|&last| rect(list).contains(rect(last).center()))
}

/// Waits until the drawer is in place and shows `view`.
fn wait_for_view(h: &mut Harness, view: View) {
    h.wait_until("the drawer on its view", SCREEN, |w| {
        w.try_query::<(&ClaudePanel, &Drawer)>()
            .is_some_and(|mut panels| {
                let mut panels = panels.iter(w);
                panels.any(|(panel, drawer)| panel.view == view && drawer.is_open())
            })
    });
    // the titles are cut to their room as the layout measures them
    h.frames(6);
    h.assert_layout_sane();
}

/// Waits until the drawer slid out.
fn wait_for_no_drawer(h: &mut Harness) {
    h.wait_until("the drawer gone", SCREEN, |w| {
        w.try_query::<&ClaudePanel>()
            .is_some_and(|mut panels| panels.iter(w).next().is_none())
    });
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_threads_of_claude_open_from_their_badge_their_key_and_their_cards() {
    let mut h = enter_world(GameFolder::new().with_world("Claude"), "Claude");
    let (house, tower, dome) = (1, 2, 3);
    tell(
        &mut h,
        [
            head(MAIN_THREAD, "Claude", ThreadState::Working),
            line(
                MAIN_THREAD,
                ThreadLine::Asked("build a small house here, and a tower behind it".into()),
            ),
            line(
                MAIN_THREAD,
                ThreadLine::Said("Two agents are on it: the house, and the tower.".into()),
            ),
            head(
                house,
                "A small wooden house by the lake",
                ThreadState::Working,
            ),
            line(
                house,
                ThreadLine::Asked("Build a house of 7 x 7 at 10 1 4, its door to the east.".into()),
            ),
            line(house, ThreadLine::Said("The walls first.".into())),
            // it looks at the place: the game draws the picture, shown in its transcript
            called(house, "look", ""),
            ClaudeNews::Look {
                ticket: 1,
                from: None,
                at: None,
                thread: Some(house),
                ortho: None,
            },
            line(
                house,
                ThreadLine::Answered {
                    ok: true,
                    detail: String::new(),
                },
            ),
            called(house, "command", "/fill 2 1 2 6 4 6 oak_planks hollow"),
            line(
                house,
                ThreadLine::Answered {
                    ok: true,
                    detail: "Filled 98 blocks".into(),
                },
            ),
            called(
                house,
                "find",
                r#"{"name":"oak_log","near":[10,64,4],"radius":32}"#,
            ),
            line(
                house,
                ThreadLine::Answered {
                    ok: true,
                    detail: r#"{"found":[[12,64,9],[14,65,3]],"nearest":[12,64,9]}"#.into(),
                },
            ),
            called(
                house,
                "furnish",
                r#"{"at":[10,2,4],"chest":["bread","torch"]}"#,
            ),
            line(
                house,
                ThreadLine::Answered {
                    ok: false,
                    detail: "no chest at 10 2 4: the block there is oak_planks".into(),
                },
            ),
            line(
                house,
                ThreadLine::Said(
                    "The chest goes inside first, then the bread and the torches, by the door \
                     on the east side so that it is the first thing seen on the way in."
                        .into(),
                ),
            ),
            called(house, "build", "58 cells: oak_door@south, glass_pane"),
            // its build half up
            ClaudeNews::Activity(Activity {
                thread: house,
                kind: ActivityKind::Build,
                at: [10.5, 3.5, 4.5],
                area: Some(([7, 1, 1], [13, 6, 7])),
            }),
            head(dome, "Glass dome", ThreadState::Working),
            called(dome, "command", "/fill -20 1 -20 -10 8 -10 glass hollow"),
            line(
                dome,
                ThreadLine::Failed(shared::messages::LangText {
                    key: "claude.missing".into(),
                    args: Vec::new(),
                }),
            ),
            head(dome, "Glass dome", ThreadState::Failed),
            head(tower, "Stone tower", ThreadState::Working),
            called(tower, "blocks", "[-14,1,-4] → [-6,6,4]"),
            line(
                tower,
                ThreadLine::Said("The tower stands, 8 blocks high.".into()),
            ),
            head(tower, "Stone tower", ThreadState::Done),
            line(
                MAIN_THREAD,
                ThreadLine::AgentEnded {
                    title: "Stone tower".into(),
                    state: ThreadState::Done,
                },
            ),
            ClaudeNews::Plan {
                steps: vec![
                    step("The house by the lake", Some(house)),
                    step("The stone tower", Some(tower)),
                    step("The glass dome", Some(dome)),
                    step("Light the path between them", None),
                ],
            },
            head(MAIN_THREAD, "Claude", ThreadState::Done),
        ],
    );
    h.wait_until("the badge of the house", SCREEN, |w| {
        w.try_query::<&ClaudeBadge>()
            .is_some_and(|mut badges| badges.iter(w).any(|badge| badge.0 == house))
    });
    h.frames(6);
    h.assert_layout_sane();
    h.snapshot("claude_badges");

    // alone, /claude asks the server to open the threads
    h.press(KeyCode::KeyT);
    h.type_text("/claude");
    h.press(KeyCode::Enter);
    h.wait_for(&L::marker::<ClaudePanel>(), SERVER);
    wait_for_view(&mut h, View::List);
    let order = |h: &mut Harness| -> Vec<ThreadId> {
        let mut cards: Vec<_> = h
            .world_mut()
            .query::<(&ThreadCard, &UiGlobalTransform)>()
            .iter(h.world())
            .map(|(card, at)| (at.translation.y, card.0))
            .collect();
        cards.sort_by(|a, b| a.0.total_cmp(&b.0));
        cards.into_iter().map(|(_, id)| id).collect()
    };
    assert_eq!(order(&mut h), [MAIN_THREAD, house, tower, dome]);
    // Claude's plan heads the list, a row a step
    assert!(h.is_visible(&L::marker::<PlanView>()));
    assert_eq!(h.count::<PlanRow>(), 4);
    h.snapshot("claude_list");

    // the agent at work comes before the one that ended: one down from Claude
    h.press(KeyCode::ArrowDown);
    h.press(KeyCode::Enter);
    wait_for_view(&mut h, View::Thread(house));
    assert!(last_line_shows(&mut h));
    assert!(
        h.is_visible(&L::marker::<StopThread>()),
        "it works: it can be stopped"
    );
    h.wait_until("the picture in its thumbnail", SCREEN, |w| {
        w.try_query_filtered::<(), (With<LookThumb>, With<ImageNode>)>()
            .is_some_and(|mut thumbs| thumbs.iter(w).next().is_some())
    });
    h.frames(2);
    h.snapshot("claude_thread");
    // a click shows it large, and Escape closes it, back to the thread
    h.click(&L::marker::<LookThumb>());
    h.wait_for(&L::marker::<PictureView>(), SCREEN);
    h.frames(3);
    h.snapshot("claude_picture");
    h.press(KeyCode::Escape);
    h.frames(3);
    assert_eq!(h.count::<PictureView>(), 0);
    wait_for_view(&mut h, View::Thread(house));
    // a call of a tool unfolds under a click, whole, with its answer
    let calls = h.find(&L::marker::<CallRow>());
    let call = calls[0];
    let unfolded = h.world().get::<CallRow>(call).unwrap().unfolded;
    let display = |h: &mut Harness| h.world().get::<Node>(unfolded).unwrap().display;
    assert_eq!(display(&mut h), Display::None, "folded at first");
    h.click_entity(call, MouseButton::Left);
    h.frames(4);
    assert_eq!(display(&mut h), Display::Flex, "unfolded by the click");
    h.assert_layout_sane();
    h.snapshot("claude_thread_unfolded");
    // it stays at its end as the lines come, more than it holds
    let more = (0..60).map(|step| line(house, ThreadLine::Said(format!("Step {step}."))));
    tell(&mut h, more);
    h.frames(4);
    assert!(last_line_shows(&mut h));
    h.snapshot("claude_thread_long");
    // unless the player scrolled up to read
    h.hover(&L::marker::<Transcript>());
    h.scroll(3.0);
    h.frames(3);
    assert!(!last_line_shows(&mut h));
    tell(&mut h, [line(house, ThreadLine::Said("One more.".into()))]);
    h.frames(4);
    assert!(!last_line_shows(&mut h));

    // Escape leads back to the list, where Stop stops the thread and opens nothing
    h.press(KeyCode::Escape);
    wait_for_view(&mut h, View::List);
    h.click(&L::marker::<StopThread>());
    h.frames(3);
    wait_for_view(&mut h, View::List);
    tell(
        &mut h,
        [head(
            house,
            "A small wooden house by the lake",
            ThreadState::Stopped,
        )],
    );
    h.wait_until("a toast of the agent that ended", SCREEN, |w| {
        w.try_query::<&AgentEndedToast>()
            .is_some_and(|mut toasts| toasts.iter(w).any(|toast| toast.0 == house))
    });
    h.wait_until("no Stop on a thread that ended", SCREEN, |w| {
        w.try_query::<(&StopThread, &Node)>()
            .is_some_and(|mut stops| stops.iter(w).all(|(_, node)| node.display == Display::None))
    });

    // then out of the drawer, which its key opens again
    h.press(KeyCode::Escape);
    wait_for_no_drawer(&mut h);
    h.press(KeyCode::F12);
    wait_for_view(&mut h, View::List);
    assert!(h.is_visible(&L::marker::<MessageField>()));
    h.press(KeyCode::Escape);
    wait_for_no_drawer(&mut h);

    // the pause menu has its button in the corner beside that of the friends, which opens the
    // drawer in place of the menu: it closes, and the drawer stays over the game
    h.press(KeyCode::Escape);
    let claude = L::marker::<ClaudeButton>().within(L::marker::<PauseMenu>());
    h.wait_for(&claude, SCREEN);
    h.frames(4);
    h.assert_layout_sane();
    h.snapshot("claude_pause");
    assert!(h.is_visible(&L::marker::<FriendsButton>()));
    assert!(h.is_visible(&claude));
    h.click(&claude);
    wait_for_view(&mut h, View::List);
    assert_eq!(h.count::<PauseMenu>(), 0, "the menu gave way to the drawer");
    h.snapshot("claude_list_from_pause");
    h.press(KeyCode::Escape);
    wait_for_no_drawer(&mut h);
    assert_eq!(
        h.count::<PauseMenu>(),
        0,
        "back to the game, not to the menu"
    );
}

/// How many entities have the component `C`.
fn how_many<C: Component>(w: &World) -> usize {
    w.try_query::<&C>()
        .map_or(0, |mut found| found.iter(w).count())
}

/// The work of the threads in the world (`ui::hud::claude::scene`): Claude's spark once it was
/// spoken to, a builder, a beam and a mark on the minimap for an agent that builds, gone once it
/// ended, and none of it while the player hides it. Saved with `UI_SNAPSHOTS=1` as
/// `claude_world` and `claude_world_behind`.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_work_of_claude_shows_in_the_world_until_it_ends_or_is_hidden() {
    let mut h = enter_world(GameFolder::new().with_world("Claude"), "Claude");
    h.frames(10);
    assert_eq!(
        how_many::<ClaudeSpark>(h.world()),
        0,
        "no spark before a talk"
    );

    // a site a few blocks ahead of the player, where its agent lays a layer
    let player = h
        .world_mut()
        .query_filtered::<&Transform, With<CurrentPlayerMarker>>()
        .single(h.world())
        .unwrap()
        .translation;
    let site = player.floor().as_ivec3() + IVec3::new(0, 0, -16);
    let layer = Activity {
        thread: 1,
        kind: ActivityKind::Build,
        at: (site.as_vec3() + Vec3::new(2.5, 0.5, 2.5)).to_array(),
        area: Some((site.to_array(), (site + IVec3::new(4, 5, 4)).to_array())),
    };
    tell(
        &mut h,
        [
            head(MAIN_THREAD, "Claude", ThreadState::Working),
            head(1, "A tower", ThreadState::Working),
            ClaudeNews::Activity(layer.clone()),
            // the work of a thread never told of is left alone
            ClaudeNews::Activity(Activity {
                thread: 9,
                ..layer.clone()
            }),
        ],
    );
    h.wait_until("the spark, a builder, its beam and its mark", SCREEN, |w| {
        how_many::<ClaudeSpark>(w) == 1
            && how_many::<ClaudeBuilder>(w) == 1
            && how_many::<BuilderBeam>(w) == 1
            && how_many::<SiteMark>(w) == 1
    });
    // the builder flies there
    h.frames(90);
    h.snapshot("claude_world");
    // from behind the player, its spark over its shoulder
    h.key_down(KeyCode::F5);
    h.frames(1);
    h.key_up(KeyCode::F5);
    h.frames(20);
    h.snapshot("claude_world_behind");
    let builder = h
        .world_mut()
        .query::<(&ClaudeBuilder, &Transform)>()
        .single(h.world())
        .map(|(builder, at)| (builder.thread, at.translation))
        .unwrap();
    assert_eq!(builder.0, 1);
    let site_middle = site.as_vec3() + Vec3::splat(2.5);
    assert!(
        builder.1.distance(site_middle) < player.distance(site_middle),
        "it left the player for the site"
    );

    // once the agent ended, the builder and the beam go, and the spark stays
    tell(&mut h, [head(1, "A tower", ThreadState::Done)]);
    h.wait_until("the builder and its beam gone", SCREEN, |w| {
        how_many::<ClaudeBuilder>(w) == 0
            && how_many::<BuilderBeam>(w) == 0
            && how_many::<SiteMark>(w) == 0
    });
    assert_eq!(how_many::<ClaudeSpark>(h.world()), 1);

    // the setting hides all of it, and shows it again
    let again = Activity { thread: 2, ..layer };
    tell(
        &mut h,
        [
            head(2, "A wall", ThreadState::Working),
            ClaudeNews::Activity(again),
        ],
    );
    h.wait_until("the builder of another agent", SCREEN, |w| {
        how_many::<ClaudeBuilder>(w) == 1
    });
    let mut settings = h.world_mut().resource_mut::<InterfaceSettings>();
    settings.claude_in_world = ClaudeInWorldChoice::Off;
    h.wait_until("nothing of Claude in the world", SCREEN, |w| {
        how_many::<ClaudeSpark>(w)
            + how_many::<ClaudeBuilder>(w)
            + how_many::<BuilderBeam>(w)
            + how_many::<SiteMark>(w)
            == 0
    });
    h.frames(10);
    assert_eq!(how_many::<ClaudeBuilder>(h.world()), 0, "it stays hidden");
    let mut settings = h.world_mut().resource_mut::<InterfaceSettings>();
    settings.claude_in_world = ClaudeInWorldChoice::On;
    h.wait_until("the spark and the builder back", SCREEN, |w| {
        how_many::<ClaudeSpark>(w) == 1 && how_many::<ClaudeBuilder>(w) == 1
    });
}

/// The key that talks to Claude (`ui::hud::claude::ask`): the drawer over the game, not the pause
/// menu, with the field that writes to Claude taking the keys; Escape closes it, back to the game.
/// Saved with `UI_SNAPSHOTS=1` as `claude_ask`.
///
/// Nothing is sent: the integrated server would hand it to the Claude Code of the computer.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_key_of_claude_opens_its_drawer_ready_to_write_over_the_game() {
    let mut h = enter_world(GameFolder::new().with_world("Claude"), "Claude");
    h.frames(10);
    h.press(KeyCode::Period);
    wait_for_view(&mut h, View::List);
    h.frames(4);
    assert_eq!(h.focused(), h.get(&L::marker::<MessageField>()));
    h.type_text("a well by the oak");
    h.frames(2);
    h.assert_layout_sane();
    h.snapshot("claude_ask");
    assert_eq!(h.count::<PauseMenu>(), 0);

    h.press(KeyCode::Escape);
    wait_for_no_drawer(&mut h);
    assert_eq!(h.count::<PauseMenu>(), 0, "Escape closed the drawer only");
    // and it opens again
    h.press(KeyCode::Period);
    wait_for_view(&mut h, View::List);
}

/// The bug caught: a goal played by a body that the player cannot follow (no card, a card off
/// the screen or over the badges), or the ghost of its build left standing once it ended. The
/// quest card shows the goal, its steps and the gauges of the body while it plays, and goes with
/// the ghost once none is told. Saved with `UI_SNAPSHOTS=1` as `claude_quest`.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_goal_played_by_a_body_shows_its_quest_card_and_the_ghost_of_its_build() {
    use shared::claude::{GhostCell, Quest, QuestState};
    let mut h = enter_world(GameFolder::new().with_world("Claude"), "Claude");
    h.frames(10);
    let quest = Quest {
        body: "claude".into(),
        goal: "have 1 diamond".into(),
        state: QuestState::Working,
        done: vec![
            "gather 3 oak_log from oak_log".into(),
            "craft oak_planks x3".into(),
        ],
        steps: vec![
            "craft crafting_table x1".into(),
            "craft stick x1".into(),
            "craft wooden_pickaxe x1 at a crafting table".into(),
            "gather 3 cobblestone from stone".into(),
            "reach y 8".into(),
        ],
        current: Some("crafting crafting_table 0/1".into()),
        detour: None,
        health: 14,
        food: 9,
        wear: Some(0.6),
        torches: 3,
        route: None,
    };
    // the ghost of a little wall over the head of the player
    let above = player_position(&mut h).floor().as_ivec3() + IVec3::Y * 4;
    let cells: Vec<GhostCell> = (0..3)
        .map(|x| GhostCell {
            at: (above + IVec3::X * x).to_array(),
            block: shared::world::BlockId::Stone,
        })
        .collect();
    tell(
        &mut h,
        [
            head(MAIN_THREAD, "Claude", ThreadState::Working),
            ClaudeNews::Quest(Some(Box::new(quest.clone()))),
            ClaudeNews::Ghost(cells.clone()),
        ],
    );
    h.wait_for(&L::marker::<QuestCard>(), SCREEN);
    h.frames(6);
    assert!(h.is_visible(&L::marker::<QuestCard>()));
    assert!(h.count::<QuestStep>() > 1, "the steps show");
    assert_eq!(h.count::<GhostBlock>(), cells.len(), "a cube a block");
    h.assert_layout_sane();
    h.snapshot("claude_quest");

    // the whole game: each stage of its route shows, inside the screen
    let stages = ["wood", "stone", "iron", "boss"];
    let whole = Quest {
        goal: "finish the game".into(),
        route: Some(shared::claude::QuestRoute {
            stages: stages.iter().map(|key| key.to_string()).collect(),
            stage: 1,
            deaths: 2,
            seconds: 4000,
        }),
        ..quest.clone()
    };
    tell(&mut h, [ClaudeNews::Quest(Some(Box::new(whole)))]);
    h.wait_until("a step for each stage", SCREEN, |w| {
        w.try_query::<&QuestStep>()
            .is_some_and(|mut steps| steps.iter(w).count() >= stages.len())
    });
    h.frames(6);
    h.assert_layout_sane();
    h.snapshot("claude_quest_route");

    tell(
        &mut h,
        [ClaudeNews::Quest(None), ClaudeNews::Ghost(Vec::new())],
    );
    h.wait_until("the card and the ghost gone", SCREEN, |w| {
        let cards = w
            .try_query::<&QuestCard>()
            .is_some_and(|mut cards| cards.iter(w).next().is_some());
        let ghost = w
            .try_query::<&GhostBlock>()
            .is_some_and(|mut blocks| blocks.iter(w).next().is_some());
        !cards && !ghost
    });
}

fn player_position(h: &mut Harness) -> Vec3 {
    h.world_mut()
        .query_filtered::<&Transform, With<CurrentPlayerMarker>>()
        .single(h.world())
        .unwrap()
        .translation
}

fn yaw(h: &mut Harness) -> f32 {
    h.world_mut()
        .query::<&crate::camera::CameraController>()
        .single(h.world())
        .unwrap()
        .angle_x
}

/// A frame of Claude's hand: walking forward, looking toward `yaw`.
fn walking(yaw: f32) -> ClaudeNews {
    ClaudeNews::Pilot(Box::new(shared::messages::PlayerFrameInput {
        inputs: [shared::messages::NetworkAction::MoveForward]
            .into_iter()
            .collect(),
        camera: Transform::from_rotation(Quat::from_rotation_y(yaw)),
        ..default()
    }))
}

/// Plays `frames` frames of the game, Claude sending a frame of its hand at each.
fn pilot_for(h: &mut Harness, frames: usize, yaw: f32) {
    for _ in 0..frames {
        tell(h, [walking(yaw)]);
        h.frames(1);
    }
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn claude_walks_the_player_until_a_key_of_its_own_takes_the_hand_back() {
    let mut h = enter_world(GameFolder::new().with_world("Claude"), "Claude");
    h.frames(10);
    let turned = 1.0;
    assert!(
        (yaw(&mut h) - turned).abs() > 0.1,
        "the view starts elsewhere"
    );
    let start = player_position(&mut h);

    tell(&mut h, [ClaudeNews::Piloting(true)]);
    pilot_for(&mut h, 40, turned);
    // the view turned as Claude looks, and the player walked that way
    assert!((yaw(&mut h) - turned).abs() < 1e-3, "{}", yaw(&mut h));
    let ahead = Quat::from_rotation_y(turned) * Vec3::NEG_Z;
    let walked = player_position(&mut h) - start;
    assert!(walked.dot(ahead) > 1.0, "walked {walked} along {ahead}");
    assert_eq!(h.count::<PilotBanner>(), 1);
    h.assert_layout_sane();
    h.snapshot("claude_piloting");

    // the key of Claude opens its drawer without taking the hand back, and Escape closes it
    h.press(KeyCode::Period);
    wait_for_view(&mut h, View::List);
    pilot_for(&mut h, 4, turned);
    h.press(KeyCode::Escape);
    wait_for_no_drawer(&mut h);
    pilot_for(&mut h, 4, turned);
    assert!(h.world().resource::<ClaudePilot>().holds());

    // a tap of a move key leaves the hand to Claude; the key held takes it back, and Claude's
    // frames are no longer played
    let left = h.world().resource::<crate::state::KeyMap>().map
        [&crate::input::data::GameAction::MoveLeft][0];
    h.press(left);
    pilot_for(&mut h, 2, turned);
    assert!(
        h.world().resource::<ClaudePilot>().holds(),
        "a tap took it back"
    );
    h.key_down(left);
    h.wait_until("the hand taken back", SCREEN, |w| {
        !w.resource::<ClaudePilot>().holds()
    });
    h.key_up(left);
    h.wait_until("the banner gone", SCREEN, |w| {
        w.try_query::<&PilotBanner>()
            .is_some_and(|mut banners| banners.iter(w).next().is_none())
    });
    pilot_for(&mut h, 10, -turned);
    assert!(
        (yaw(&mut h) + turned).abs() > 0.1,
        "the view stays the player's"
    );
}

/// Has Claude propose three little walls ahead of the player, the last one a renovation, and
/// waits for the card; returns how many cells change in all.
fn propose_walls(h: &mut Harness) -> usize {
    use crate::ui::hud::claude::proposal::ProposalCard;
    use shared::claude::{CellChange, Proposal, ProposalVariant, ProposedCell};
    let at = player_position(h).floor().as_ivec3() + IVec3::new(0, 1, -6);
    let wall = |change: CellChange| -> Vec<ProposedCell> {
        (0..3)
            .flat_map(|x| (0..2).map(move |y| IVec3::new(x, y, 0)))
            .map(|step| ProposedCell {
                at: (at + step).to_array(),
                block: (change != CellChange::Removed).then_some(shared::world::BlockId::Stone),
                change: if step.y == 1 {
                    change
                } else {
                    CellChange::Added
                },
            })
            .collect()
    };
    let variants: Vec<ProposalVariant> =
        [CellChange::Added, CellChange::Added, CellChange::Removed]
            .into_iter()
            .enumerate()
            .map(|(index, change)| ProposalVariant {
                label: format!("variant {index}"),
                offset: [index as i32 * 6, 0, 0],
                cells: wall(change),
            })
            .collect();
    let cubes: usize = variants.iter().map(|variant| variant.cells.len()).sum();
    let proposal = Proposal {
        id: 7,
        about: "a wall".into(),
        variants,
    };
    tell(h, [ClaudeNews::Proposal(Some(Box::new(proposal)))]);
    h.wait_for(&L::marker::<ProposalCard>(), SCREEN);
    h.frames(6);
    cubes
}

/// Whether the card and the hologram of a proposal are gone.
fn no_proposal(w: &World) -> bool {
    use crate::ui::hud::claude::proposal::{HologramBlock, ProposalCard};
    let cards = w
        .try_query::<&ProposalCard>()
        .is_some_and(|mut cards| cards.iter(w).next().is_some());
    let cubes = w
        .try_query::<&HologramBlock>()
        .is_some_and(|mut blocks| blocks.iter(w).next().is_some());
    !cards && !cubes
}

/// The bug caught: a proposal of Claude the player cannot see or answer (no hologram, the
/// variants drawn over one another, no card), or an Escape that refuses it and opens the pause
/// menu too. The variants show side by side as holograms with a card naming them; a number
/// points at one; Escape refuses them, takes the hologram and the card away, and opens no menu.
/// Saved with `UI_SNAPSHOTS=1` as `claude_proposal`.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_proposal_shows_its_variants_as_holograms_and_escape_refuses_it() {
    use crate::ui::hud::claude::proposal::{
        ClaudeProposal, HologramBlock, ProposalCard, ProposalRow,
    };
    let mut h = enter_world(GameFolder::new().with_world("Claude"), "Claude");
    h.frames(10);
    let cubes = propose_walls(&mut h);
    assert!(h.is_visible(&L::marker::<ProposalCard>()));
    assert_eq!(h.count::<HologramBlock>(), cubes, "a cube a cell changed");
    assert_eq!(h.count::<ProposalRow>(), 3, "a row a variant");
    h.assert_layout_sane();
    h.snapshot("claude_proposal");
    // the second one pointed at
    h.press(KeyCode::Digit2);
    h.frames(3);
    assert_eq!(h.world().resource::<ClaudeProposal>().chosen, 1);
    // refused: gone, and no pause menu
    h.press(KeyCode::Escape);
    h.wait_until("the proposal gone", SCREEN, no_proposal);
    h.frames(3);
    assert_eq!(
        h.count::<PauseMenu>(),
        0,
        "Escape refused the proposal only"
    );
}

/// The bug caught: on a phone, a proposal of Claude that nothing on the screen answers. A tap on a
/// variant points at it, and a button accepts it and another refuses them all, within the window
/// and clear of the buttons over the game. Saved with `UI_SNAPSHOTS=1` as `claude_proposal_touch`.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_fingers_choose_a_variant_of_a_proposal_and_accept_or_refuse_it() {
    use crate::ui::hud::claude::proposal::ClaudeProposal;
    let mut h = enter_world(GameFolder::new().with_world("Tapped"), "Tapped");
    h.use_touch();
    // a phone on its side
    h.resize(1333, 600);
    h.frames(10);
    for answer in ["claude.proposal.accept", "claude.proposal.refuse"] {
        propose_walls(&mut h);
        h.assert_layout_sane();
        h.snapshot("claude_proposal_touch");
        h.tap(&L::role(Role::Button, "variant 1"));
        h.frames(3);
        assert_eq!(h.world().resource::<ClaudeProposal>().chosen, 1);
        h.tap(&L::role_lang(Role::Button, answer));
        h.wait_until("the proposal answered", SCREEN, no_proposal);
        assert_eq!(h.count::<PauseMenu>(), 0);
    }
}

/// The suggestions under Claude's last answer (`ui::hud::claude::chips`): buttons over the field
/// that writes to Claude, which a click sends and takes away. Saved with `UI_SNAPSHOTS=1` as
/// `claude_chips`.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_suggestions_of_claude_show_as_buttons_and_go_once_one_is_sent() {
    use crate::ui::hud::claude::chips::Chip;
    use crate::ui::hud::claude::threads::ClaudeThreads;
    let mut h = enter_world(GameFolder::new().with_world("Chips"), "Chips");
    tell(
        &mut h,
        [
            line(MAIN_THREAD, ThreadLine::Asked("a tower".into())),
            line(MAIN_THREAD, ThreadLine::Said("A tower, behind you.".into())),
            ClaudeNews::Chips {
                thread: MAIN_THREAD,
                chips: vec!["Add a garden".into(), "Light it up".into()],
            },
            ClaudeNews::Show,
        ],
    );
    wait_for_view(&mut h, View::List);
    h.wait_for(&L::marker::<Chip>(), SCREEN);
    h.frames(4);
    h.assert_layout_sane();
    h.snapshot("claude_chips");
    let chips = h.find(&L::marker::<Chip>());
    assert_eq!(chips.len(), 2);
    h.click_entity(chips[0], MouseButton::Left);
    h.wait_until("the suggestions gone", SCREEN, |w| how_many::<Chip>(w) == 0);
    assert!(h.world().resource::<ClaudeThreads>().chips.is_empty());
}

/// The friends of the host in the drawer of the threads (`ui::hud::claude::friends`): a row per
/// friend the server tells, whose button gives the next right, which the server keeps and tells
/// back. Saved with `UI_SNAPSHOTS=1` as `claude_friends`.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_host_gives_a_friend_a_right_from_the_drawer_of_the_threads() {
    use crate::ui::hud::claude::friends::RightButton;
    use crate::ui::hud::claude::threads::ClaudeThreads;
    use shared::claude::{FriendAccess, FriendRight};
    let mut h = enter_world(GameFolder::new().with_world("Friends"), "Friends");
    tell(&mut h, [ClaudeNews::Show]);
    wait_for_view(&mut h, View::List);
    let bob = FriendAccess {
        name: "Bob".into(),
        here: true,
        ..Default::default()
    };
    // the server answers the drawer that opens with its own list, none here: told again until
    // the row stays
    let mut button = None;
    for _ in 0..60 {
        tell(&mut h, [ClaudeNews::Friends(vec![bob.clone()])]);
        h.frames(4);
        button = h.find(&L::marker::<RightButton>()).first().copied();
        if button.is_some() {
            break;
        }
    }
    let button = button.expect("the row of the friend");
    h.assert_layout_sane();
    h.snapshot("claude_friends");
    h.click_entity(button, MouseButton::Left);
    h.wait_until("the right kept by the server", SERVER, |w| {
        let friends = &w.resource::<ClaudeThreads>().friends;
        friends
            .iter()
            .any(|friend| friend.name == bob.name && friend.right == FriendRight::Read)
    });
}
