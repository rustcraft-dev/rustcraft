//! The screen of a gantry (`docs/rfcs/ship-modules.md`, Yard), opened by a right click on it: the
//! plans it builds, and for the one chosen its size, its parts with how many the player carries,
//! and the button that starts it. While the gantry works, how far it is, the part it waits for,
//! and the button that stops it. Escape closes it; the gantry goes on.

use accesskit::Role;
use bevy::{
    a11y::AccessibilityNode,
    input_focus::{tab_navigation::TabGroup, InputFocus},
    prelude::*,
    ui::InteractionDisabled,
    ui_widgets::{observe, Activate},
};
use bevy_renet::RenetClient;
use shared::players::{Inventory, Player};
use shared::vehicles::flight::Way;
use shared::vehicles::msg::{GantryWork, Plan, ShipMsg};

use super::shop::{carried, item_icon, text};
use crate::i18n::{item_name, tr, tr_known, trf};
use crate::input::data::GameAction;
use crate::input::keyboard::is_action_just_pressed;
use crate::player::CurrentPlayerMarker;
use crate::state::{GameState, KeyMap};
use crate::ui::assets::{FONT_PATH, MONO_FONT_PATH};
use crate::ui::hud::{UIMode, UiDialog};
use crate::ui::theme;
use crate::ui::widgets::button::{button, ButtonVariant};
use crate::ui::widgets::focus::{keep_focus_inside, release_focus};
use crate::ui::widgets::hints::{hint_bar, Hint, HINT_BAR_HEIGHT};
use crate::ui::widgets::list::spawn_scroll_page;
use crate::ui::widgets::progress::{progress_bar, ProgressBar};
use crate::ui::widgets::raised_bevel;
use crate::vehicles::ships::send;
use crate::world::MaterialResource;

const HINTS: [Hint; 2] = [
    Hint {
        keys: "Tab",
        action: "Move",
    },
    Hint {
        keys: "Esc",
        action: "Close",
    },
];

const PANEL_WIDTH: f32 = 940.0;
const PANEL_HEIGHT: f32 = 560.0;
/// The width of the list of the plans.
const PLANS_WIDTH: f32 = 330.0;
/// The side of the icon of a part.
const PART_ICON: f32 = 24.0;

/// The gantry the player opened, and what the server told of it.
#[derive(Resource, Default, Debug)]
pub struct GantryScreen {
    /// The one to ask the plans of, at the next frame.
    asked: Option<IVec3>,
    open: Option<Open>,
}

#[derive(Debug, Clone, PartialEq)]
struct Open {
    at: IVec3,
    plans: Vec<Plan>,
    work: Option<GantryWork>,
    chosen: usize,
}

impl GantryScreen {
    /// Asks for the plans of the gantry at `at`, which open the screen.
    pub fn ask(&mut self, at: IVec3) {
        self.asked = Some(at);
    }

    /// Opens the screen on `plans`, at the one the gantry is building.
    pub fn show(&mut self, at: IVec3, plans: Vec<Plan>, work: Option<GantryWork>) {
        let chosen = work
            .as_ref()
            .and_then(|work| plans.iter().position(|plan| plan.name == work.plan))
            .unwrap_or(0);
        self.open = Some(Open {
            at,
            plans,
            work,
            chosen,
        });
    }

    /// Takes in how far the gantry at `at` is.
    pub fn told(&mut self, at: IVec3, work: Option<GantryWork>) {
        if let Some(open) = self.open.as_mut().filter(|open| open.at == at) {
            open.work = work;
        }
    }
}

/// The root of the screen.
#[derive(Component)]
pub struct GantryRoot;

/// What is filled again when the screen changes: the plans, and the one chosen.
#[derive(Component)]
struct PlanList;
#[derive(Component)]
struct PlanDetail;

/// The button that starts the gantry on the plan chosen, or stops it.
#[derive(Component)]
pub struct WorkButton;

/// The button that starts it with the maneuvering ring the plan lacks.
#[derive(Component)]
pub struct RingButton;

/// A plan of the list.
#[derive(Component)]
pub struct PlanButton;

pub fn gantry_plugin(app: &mut App) {
    app.add_systems(
        Update,
        (ask_plans, close_on_escape, show_gantry)
            .chain()
            .run_if(in_state(GameState::Game)),
    )
    .add_systems(
        OnExit(GameState::Game),
        |mut screen: ResMut<GantryScreen>| {
            *screen = GantryScreen::default();
        },
    );
}

/// The name of a plan: a prefab's in the language of the game, a player's as it was saved.
fn plan_name(name: &str) -> String {
    tr_known(&format!("plan.{name}")).map_or_else(|| name.to_string(), str::to_string)
}

fn ask_plans(mut screen: ResMut<GantryScreen>, mut client: Option<ResMut<RenetClient>>) {
    if screen.asked.is_some() {
        if let Some(at) = screen.asked.take() {
            send(&mut client, &ShipMsg::OpenGantry { at });
        }
    }
}

fn close_on_escape(
    keys: Res<ButtonInput<KeyCode>>,
    key_map: Res<KeyMap>,
    ui_mode: Res<UIMode>,
    roots: Query<(), With<GantryRoot>>,
    mut screen: ResMut<GantryScreen>,
) {
    let closes = is_action_just_pressed(GameAction::Escape, &keys, &key_map)
        || is_action_just_pressed(GameAction::ToggleInventory, &keys, &key_map);
    if !roots.is_empty() && *ui_mode != UIMode::Typing && closes {
        screen.open = None;
    }
}

/// What the screen shows: filled again only when it changes, since a button spawned again
/// between the press and the release of a click is never clicked.
#[derive(PartialEq, Clone)]
struct Shown {
    open: Open,
    carried: Vec<u32>,
    free: bool,
}

#[allow(clippy::too_many_arguments)]
fn show_gantry(
    mut commands: Commands,
    screen: Res<GantryScreen>,
    (inventory, player): (Res<Inventory>, Query<&Player, With<CurrentPlayerMarker>>),
    materials: Res<MaterialResource>,
    roots: Query<Entity, With<GantryRoot>>,
    lists: Query<Entity, With<PlanList>>,
    details: Query<Entity, With<PlanDetail>>,
    assets: Res<AssetServer>,
    mut focus: ResMut<InputFocus>,
    parents: Query<&ChildOf>,
    mut shown: Local<Option<Shown>>,
) {
    let Some(open) = &screen.open else {
        for root in &roots {
            release_focus(root, &mut focus, &parents);
            commands.entity(root).despawn();
        }
        *shown = None;
        return;
    };
    if roots.is_empty() {
        spawn_screen(&mut commands, &assets);
        // filled once its nodes are there
        *shown = None;
        return;
    }
    let parts = open.plans.get(open.chosen).map(|plan| &plan.parts[..]);
    let now = Shown {
        open: open.clone(),
        carried: parts
            .unwrap_or_default()
            .iter()
            .map(|(item, _)| carried(&inventory, *item))
            .collect(),
        free: player
            .single()
            .is_ok_and(|player| player.game_mode.is_creative()),
    };
    let before = shown.replace(now.clone());
    if before.as_ref() == Some(&now) {
        return;
    }
    let font: Handle<Font> = assets.load(FONT_PATH);
    let same_list = before.is_some_and(|before| {
        (before.open.chosen, &before.open.plans) == (now.open.chosen, &now.open.plans)
    });
    for list in lists.iter().filter(|_| !same_list) {
        fill_plans(&mut commands, list, &now.open, &font);
    }
    for detail in &details {
        fill_detail(&mut commands, detail, &now, &materials, &font);
    }
}

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}

fn spawn_screen(commands: &mut Commands, assets: &AssetServer) {
    let font: Handle<Font> = assets.load(FONT_PATH);
    let root = commands
        .spawn((
            GantryRoot,
            UiDialog,
            Visibility::Visible,
            AccessibilityNode(accesskit::Node::new(Role::Dialog)),
            AccessibleLabel::new(tr("gantry.title")),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect {
                    top: px(theme::space_l()),
                    bottom: px(HINT_BAR_HEIGHT + theme::space_l()),
                    left: px(theme::space_l()),
                    right: px(theme::space_l()),
                },
                ..default()
            },
            BackgroundColor(theme::bevel_lo().with_alpha(0.55)),
            GlobalZIndex(6),
            TabGroup::modal(),
            DespawnOnExit(GameState::Game),
        ))
        .id();
    let panel = commands
        .spawn((
            Node {
                width: px(PANEL_WIDTH),
                max_width: percent(100),
                height: px(PANEL_HEIGHT),
                max_height: percent(100),
                padding: UiRect::all(px(theme::space_l())),
                border: UiRect::all(px(theme::bevel_width())),
                ..column(theme::space_m())
            },
            BackgroundColor(theme::panel()),
            raised_bevel(),
            ChildOf(root),
        ))
        .id();
    commands.spawn((
        text(tr("gantry.title"), theme::font_xl(), theme::text(), &font),
        ChildOf(panel),
    ));
    let body = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_height: px(0),
                column_gap: px(theme::space_l()),
                ..default()
            },
            ChildOf(panel),
        ))
        .id();
    let side = commands
        .spawn((
            Node {
                width: px(PLANS_WIDTH),
                flex_shrink: 0.0,
                min_height: px(0),
                ..default()
            },
            ChildOf(body),
        ))
        .id();
    let (frame, list) = spawn_scroll_page(commands, theme::space_s());
    commands.entity(frame).insert(ChildOf(side));
    commands.entity(list).insert(PlanList);
    commands.spawn((
        PlanDetail,
        Node {
            flex_grow: 1.0,
            min_width: px(0),
            min_height: px(0),
            ..column(theme::space_s())
        },
        ChildOf(body),
    ));
    commands.spawn((
        hint_bar(&HINTS, font, assets.load(MONO_FONT_PATH)),
        ChildOf(root),
    ));
    keep_focus_inside(commands, root, None);
}

/// The plans, the one chosen in the colour of the main buttons.
fn fill_plans(commands: &mut Commands, list: Entity, open: &Open, font: &Handle<Font>) {
    commands.entity(list).despawn_related::<Children>();
    for (index, plan) in open.plans.iter().enumerate() {
        let variant = if index == open.chosen {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Default
        };
        commands.spawn((
            PlanButton,
            button(&plan_name(&plan.name), variant, font.clone()),
            ChildOf(list),
            observe(move |_: On<Activate>, mut screen: ResMut<GantryScreen>| {
                if let Some(open) = &mut screen.open {
                    open.chosen = index;
                }
            }),
        ));
    }
}

/// The flight check of `plan`: how fast it gains speed each of the six ways, in red where nothing
/// pushes it. Nothing for a vehicle that no jet pushes.
fn show_flight(commands: &mut Commands, detail: Entity, plan: &Plan, font: &Handle<Font>) {
    if plan.pushed.iter().all(|&speed| speed <= 0.0) && plan.ring.is_none() {
        return;
    }
    let lacks = plan.pushed.iter().any(|&speed| speed <= 0.0);
    commands.spawn((
        text(
            tr(if lacks {
                "gantry.lacks"
            } else {
                "gantry.flight"
            }),
            theme::font_s(),
            if lacks {
                theme::danger()
            } else {
                theme::muted()
            },
            font,
        ),
        ChildOf(detail),
    ));
    let ways = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(theme::space_s()),
                row_gap: px(theme::space_xs()),
                flex_shrink: 0.0,
                ..default()
            },
            ChildOf(detail),
        ))
        .id();
    for way in Way::ALL {
        let speed = plan.pushed[way.index()];
        let name = tr(way_key(way));
        let (said, tint) = if speed > 0.0 {
            let speed = format!("{speed:.1}");
            let said = trf("gantry.way", &[("way", &name), ("speed", &speed)]);
            (said, theme::text())
        } else {
            (
                trf("gantry.way_missing", &[("way", &name)]),
                theme::danger(),
            )
        };
        commands.spawn((
            Node {
                width: percent(31),
                ..default()
            },
            ChildOf(ways),
            children![text(said, theme::font_s(), tint, font)],
        ));
    }
}

/// The lang key of the name of `way`.
pub fn way_key(way: Way) -> &'static str {
    match way {
        Way::Ahead => "way.ahead",
        Way::Back => "way.back",
        Way::Right => "way.right",
        Way::Left => "way.left",
        Way::Up => "way.up",
        Way::Down => "way.down",
    }
}

/// The plan chosen: its size, its parts, and what the gantry does.
fn fill_detail(
    commands: &mut Commands,
    detail: Entity,
    shown: &Shown,
    materials: &MaterialResource,
    font: &Handle<Font>,
) {
    commands.entity(detail).despawn_related::<Children>();
    let open = &shown.open;
    let Some(plan) = open.plans.get(open.chosen) else {
        commands.spawn((
            text(tr("gantry.no_plan"), theme::font_m(), theme::muted(), font),
            ChildOf(detail),
        ));
        return;
    };
    let size = trf(
        "gantry.size",
        &[
            ("width", &plan.size.x),
            ("length", &plan.size.z),
            ("height", &plan.size.y),
        ],
    );
    commands.spawn((
        text(plan_name(&plan.name), theme::font_l(), theme::text(), font),
        ChildOf(detail),
    ));
    commands.spawn((
        text(size, theme::font_s(), theme::muted(), font),
        ChildOf(detail),
    ));
    show_flight(commands, detail, plan, font);
    let (frame, parts) = spawn_scroll_page(commands, theme::space_xs());
    commands.entity(frame).insert(ChildOf(detail));
    let has = shown.carried.iter().copied().chain(std::iter::repeat(0));
    for ((item, count), has) in plan.parts.iter().rev().zip(
        has.take(plan.parts.len())
            .collect::<Vec<_>>()
            .into_iter()
            .rev(),
    ) {
        // a gantry takes from the chests beside it too: what is carried is told, never refused
        let tint = if shown.free || has >= *count {
            theme::ok()
        } else {
            theme::text()
        };
        let counted = if shown.free {
            count.to_string()
        } else {
            format!("{has} / {count}")
        };
        commands.spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(theme::space_s()),
                padding: UiRect::right(px(theme::space_s())),
                ..default()
            },
            ChildOf(parts),
            children![
                item_icon(*item, PART_ICON, materials),
                (
                    text(item_name(*item), theme::font_m(), theme::text(), font),
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                ),
                text(counted, theme::font_m(), tint, font),
            ],
        ));
    }
    let foot = commands
        .spawn((column(theme::space_s()), ChildOf(detail)))
        .id();
    if let Some(work) = &open.work {
        let said = match work.missing {
            Some(item) => trf("gantry.missing", &[("item", &item_name(item))]),
            None => trf(
                "gantry.working",
                &[
                    ("plan", &plan_name(&work.plan)),
                    ("done", &work.done),
                    ("of", &work.of),
                ],
            ),
        };
        let tint = if work.missing.is_some() {
            theme::danger()
        } else {
            theme::text()
        };
        commands.spawn((text(said, theme::font_m(), tint, font), ChildOf(foot)));
        commands
            .spawn((progress_bar(tr("gantry.progress")), ChildOf(foot)))
            .insert(ProgressBar(work.done as f32 / work.of.max(1) as f32));
    } else {
        commands.spawn((
            text(tr("gantry.help"), theme::font_s(), theme::muted(), font),
            ChildOf(foot),
        ));
    }
    if let (None, Some(ring)) = (&open.work, plan.ring) {
        let (at, name) = (open.at, plan.name.clone());
        let label = tr("gantry.build_ring");
        let action = commands
            .spawn((
                RingButton,
                button(label, ButtonVariant::Primary, font.clone()),
                ChildOf(foot),
                observe(
                    move |_: On<Activate>, mut client: Option<ResMut<RenetClient>>| {
                        let msg = ShipMsg::Build {
                            at,
                            plan: name.clone(),
                            ring: true,
                        };
                        send(&mut client, &msg);
                    },
                ),
            ))
            .id();
        commands
            .entity(action)
            .with_child(item_icon(ring, PART_ICON, materials));
    }
    let (label, variant) = if open.work.is_some() {
        ("gantry.stop", ButtonVariant::Danger)
    } else if plan.ring.is_some() {
        ("gantry.build", ButtonVariant::Default)
    } else {
        ("gantry.build", ButtonVariant::Primary)
    };
    let action = commands
        .spawn((
            WorkButton,
            button(tr(label), variant, font.clone()),
            ChildOf(foot),
            observe(
                |_: On<Activate>,
                 screen: Res<GantryScreen>,
                 mut client: Option<ResMut<RenetClient>>| {
                    let Some(open) = &screen.open else { return };
                    let at = open.at;
                    let msg = match (&open.work, open.plans.get(open.chosen)) {
                        (Some(_), _) => ShipMsg::StopBuilding { at },
                        (None, Some(plan)) => ShipMsg::Build {
                            at,
                            plan: plan.name.clone(),
                            ring: false,
                        },
                        (None, None) => return,
                    };
                    send(&mut client, &msg);
                },
            ),
        ))
        .id();
    if plan.parts.is_empty() {
        commands.entity(action).insert(InteractionDisabled);
    }
}
