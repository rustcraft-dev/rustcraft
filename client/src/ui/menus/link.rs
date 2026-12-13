//! The screen of two connectors locked together (`docs/rfcs/ship-modules.md`, Connectors), opened
//! by the key of the connectors at the helm or by a right click on one of them: what each side
//! holds, side by side, which a click sends across; the way the power and the ergol go; and the
//! button that lets go. Escape closes it; what it started goes on.

use accesskit::Role;
use bevy::{
    a11y::AccessibilityNode,
    input_focus::{tab_navigation::TabGroup, InputFocus},
    prelude::*,
    ui::Checked,
    ui_widgets::{observe, Activate},
};
use bevy_renet::RenetClient;
use shared::vehicles::msg::{Flow, Flowing, LinkView, ShipMsg};
use shared::vehicles::VehicleId;
use shared::world::ItemId;

use super::shop::{item_icon, text};
use crate::i18n::{item_name, tr, trf};
use crate::input::data::GameAction;
use crate::input::keyboard::is_action_just_pressed;
use crate::state::{GameState, KeyMap};
use crate::ui::assets::{FONT_PATH, MONO_FONT_PATH};
use crate::ui::hud::inventory::bound_key;
use crate::ui::hud::{UIMode, UiDialog};
use crate::ui::theme;
use crate::ui::widgets::button::{button, ButtonVariant};
use crate::ui::widgets::focus::{keep_focus_inside, release_focus};
use crate::ui::widgets::hints::{hint_bar, Hint, HINT_BAR_HEIGHT};
use crate::ui::widgets::list::spawn_scroll_page;
use crate::ui::widgets::progress::{progress_bar_filled, ProgressBar};
use crate::ui::widgets::raised_bevel;
use crate::ui::widgets::segmented::{
    select_segment, spawn_segmented, Segment, SegmentChange, Segmented,
};
use crate::vehicles::ships::send;
use crate::world::MaterialResource;

const HINTS: [Hint; 3] = [
    Hint {
        keys: "Click",
        action: "Send a stack",
    },
    Hint {
        keys: "Shift",
        action: "Send them all",
    },
    Hint {
        keys: "Esc",
        action: "Close",
    },
];

const PANEL_WIDTH: f32 = 1040.0;
const PANEL_HEIGHT: f32 = 560.0;
/// The width of what stands between the two sides.
const MIDDLE_WIDTH: f32 = 300.0;
const ICON: f32 = 24.0;
/// What a click sends.
const A_STACK: u32 = 64;

/// The link whose screen the player opened, and what the server told of it.
#[derive(Resource, Default, Debug)]
pub struct LinkScreen {
    /// The vehicle whose link to ask for, at the next frame.
    asked: Option<VehicleId>,
    /// Whether what the server tells is still wanted.
    wanted: bool,
    view: Option<Box<LinkView>>,
}

impl LinkScreen {
    /// Asks for the link of `vehicle`, which opens the screen.
    pub fn ask(&mut self, vehicle: VehicleId) {
        self.asked = Some(vehicle);
    }

    /// Takes in what goes through the link: none once it is undone.
    pub fn told(&mut self, view: Option<Box<LinkView>>) {
        self.wanted &= view.is_some();
        self.view = view.filter(|_| self.wanted);
    }
}

/// The root of the screen.
#[derive(Component)]
pub struct LinkRoot;

/// The list of what the side of this rank holds.
#[derive(Component)]
struct SideList(usize);

/// An item of a side: a click sends it across.
#[derive(Component)]
pub struct Sendable {
    pub item: ItemId,
    /// Whether it goes to the near side.
    pub to_near: bool,
}

/// The button that unlocks the connectors.
#[derive(Component)]
pub struct LetGoButton;

/// A figure of the screen, written again in place: a button spawned again between the press and
/// the release of a click is never clicked.
#[derive(Component, Clone, Copy)]
enum Figure {
    Slots(usize),
    Count(usize, ItemId),
    Tank(Flowing, usize),
    Power,
    Carrying,
}

/// The choice of the way something goes.
#[derive(Component)]
struct Ways(Flowing);

/// The gauge of what a side holds.
#[derive(Component, Clone, Copy)]
struct Gauge(Flowing, usize);

pub fn link_plugin(app: &mut App) {
    app.init_resource::<LinkScreen>()
        .add_systems(
            Update,
            (press_keys, ask_link, show_link, write_figures, show_flows)
                .chain()
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(OnExit(GameState::Game), |mut screen: ResMut<LinkScreen>| {
            *screen = LinkScreen::default();
        });
}

fn ask_link(mut screen: ResMut<LinkScreen>, mut client: Option<ResMut<RenetClient>>) {
    if screen.asked.is_some() {
        if let Some(vehicle) = screen.asked.take() {
            screen.wanted = true;
            send(&mut client, &ShipMsg::OpenLink { vehicle });
        }
    }
}

/// Escape closes the screen, and the key of the connectors lets go.
fn press_keys(
    keys: Res<ButtonInput<KeyCode>>,
    key_map: Res<KeyMap>,
    ui_mode: Res<UIMode>,
    roots: Query<(), With<LinkRoot>>,
    mut screen: ResMut<LinkScreen>,
    mut client: Option<ResMut<RenetClient>>,
) {
    if roots.is_empty() || *ui_mode == UIMode::Typing {
        return;
    }
    let pressed = |action| is_action_just_pressed(action, &keys, &key_map);
    if pressed(GameAction::Couple) {
        send(&mut client, &ShipMsg::Uncouple);
    } else if pressed(GameAction::Escape) || pressed(GameAction::ToggleInventory) {
        (screen.wanted, screen.view) = (false, None);
        send(&mut client, &ShipMsg::CloseLink);
    }
}

/// The items of the side `rank` of `view`, by name: an order that what is carried does not change.
fn items_of(view: &LinkView, rank: usize) -> Vec<ItemId> {
    let mut items: Vec<ItemId> = view.sides[rank]
        .items
        .iter()
        .map(|(item, _)| *item)
        .collect();
    items.sort_by_cached_key(|item| item_name(*item));
    items
}

/// What the nodes of the screen are for: they are spawned again only when it changes.
#[derive(PartialEq)]
struct Shown {
    items: [Vec<ItemId>; 2],
    to_base: bool,
}

#[allow(clippy::too_many_arguments)]
fn show_link(
    mut commands: Commands,
    screen: Res<LinkScreen>,
    materials: Res<MaterialResource>,
    key_map: Res<KeyMap>,
    roots: Query<Entity, With<LinkRoot>>,
    lists: Query<(Entity, &SideList)>,
    assets: Res<AssetServer>,
    mut focus: ResMut<InputFocus>,
    parents: Query<&ChildOf>,
    mut shown: Local<Option<Shown>>,
) {
    let mut close = || {
        for root in &roots {
            release_focus(root, &mut focus, &parents);
            commands.entity(root).despawn();
        }
    };
    let Some(view) = &screen.view else {
        close();
        *shown = None;
        return;
    };
    let now = Shown {
        items: [items_of(view, 0), items_of(view, 1)],
        to_base: view.to_base,
    };
    let font: Handle<Font> = assets.load(FONT_PATH);
    let same = shown.as_ref().filter(|_| !roots.is_empty());
    if same.is_none_or(|before| before.to_base != now.to_base) {
        close();
        spawn_screen(&mut commands, &assets, view, &key_map);
        // filled once its nodes are there
        *shown = Some(Shown {
            items: default(),
            ..now
        });
        return;
    }
    let before = shown.replace(now);
    let (Some(before), Some(now)) = (before, shown.as_ref()) else {
        return;
    };
    for (list, side) in &lists {
        if before.items[side.0] != now.items[side.0] {
            fill_side(
                &mut commands,
                list,
                side.0,
                &now.items[side.0],
                &materials,
                &font,
            );
        }
    }
}

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}

/// The names of the sides of `view`.
fn side_names(view: &LinkView) -> [&'static str; 2] {
    let far = if view.to_base {
        "link.base"
    } else {
        "link.other_ship"
    };
    [tr("link.ship"), tr(far)]
}

fn spawn_screen(commands: &mut Commands, assets: &AssetServer, view: &LinkView, keys: &KeyMap) {
    let font: Handle<Font> = assets.load(FONT_PATH);
    let root = commands
        .spawn((
            LinkRoot,
            UiDialog,
            Visibility::Visible,
            AccessibilityNode(accesskit::Node::new(Role::Dialog)),
            AccessibleLabel::new(tr("link.title")),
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
        text(tr("link.title"), theme::font_xl(), theme::text(), &font),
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
    let names = side_names(view);
    spawn_side(commands, body, 0, names[0], &font);
    let middle = commands
        .spawn((
            Node {
                width: px(MIDDLE_WIDTH),
                flex_shrink: 0.0,
                ..column(theme::space_m())
            },
            ChildOf(body),
        ))
        .id();
    for (of, flow) in [(Flowing::Energy, view.energy), (Flowing::Ergol, view.ergol)] {
        spawn_flow(commands, middle, of, flow, names, &font);
    }
    commands.spawn((
        Figure::Carrying,
        text("", theme::font_s(), theme::accent(), &font),
        ChildOf(middle),
    ));
    commands.spawn((
        button(tr("link.stop"), ButtonVariant::Default, font.clone()),
        ChildOf(middle),
        observe(|_: On<Activate>, mut client: Option<ResMut<RenetClient>>| {
            send(&mut client, &ShipMsg::StopCarrying);
        }),
    ));
    let key = bound_key(Some(keys), GameAction::Couple);
    commands.spawn((
        LetGoButton,
        button(
            &trf("link.let_go", &[("key", &key)]),
            ButtonVariant::Danger,
            font.clone(),
        ),
        ChildOf(middle),
        observe(|_: On<Activate>, mut client: Option<ResMut<RenetClient>>| {
            send(&mut client, &ShipMsg::Uncouple);
        }),
    ));
    spawn_side(commands, body, 1, names[1], &font);
    commands.spawn((
        hint_bar(&HINTS, font, assets.load(MONO_FONT_PATH)),
        ChildOf(root),
    ));
    keep_focus_inside(commands, root, None);
}

/// A side: its name, how full its chests are, what they hold, and the button that sends it all.
fn spawn_side(commands: &mut Commands, body: Entity, rank: usize, name: &str, font: &Handle<Font>) {
    let side = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                min_height: px(0),
                ..column(theme::space_s())
            },
            ChildOf(body),
        ))
        .id();
    commands.spawn((
        text(name, theme::font_l(), theme::text(), font),
        ChildOf(side),
    ));
    commands.spawn((
        Figure::Slots(rank),
        text("", theme::font_s(), theme::muted(), font),
        ChildOf(side),
    ));
    let (frame, list) = spawn_scroll_page(commands, theme::space_xs());
    commands.entity(frame).insert(ChildOf(side));
    commands.entity(list).insert(SideList(rank));
    let to_near = rank == 1;
    commands.spawn((
        button(
            tr(if to_near { "link.load" } else { "link.unload" }),
            ButtonVariant::Primary,
            font.clone(),
        ),
        ChildOf(side),
        observe(
            move |_: On<Activate>, mut client: Option<ResMut<RenetClient>>| {
                let all = ShipMsg::Carry {
                    item: None,
                    nb: u32::MAX,
                    to_near,
                };
                send(&mut client, &all);
            },
        ),
    ));
}

/// What flows by itself: what each side holds of it, and the way it goes.
fn spawn_flow(
    commands: &mut Commands,
    middle: Entity,
    of: Flowing,
    flow: Flow,
    names: [&str; 2],
    font: &Handle<Font>,
) {
    let part = commands
        .spawn((column(theme::space_xs()), ChildOf(middle)))
        .id();
    let (name, fill) = match of {
        Flowing::Energy => (tr("link.energy"), theme::accent()),
        Flowing::Ergol => (tr("link.ergol"), theme::ok()),
    };
    commands.spawn((
        text(name, theme::font_m(), theme::text(), font),
        ChildOf(part),
    ));
    for (rank, side) in names.into_iter().enumerate() {
        commands.spawn((
            Node {
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            ChildOf(part),
            children![
                text(side, theme::font_s(), theme::muted(), font),
                (
                    Figure::Tank(of, rank),
                    text("", theme::font_s(), theme::text(), font)
                ),
            ],
        ));
        commands.spawn((
            Gauge(of, rank),
            progress_bar_filled(&format!("{name}, {side}"), fill),
            ChildOf(part),
        ));
    }
    let ways = Segmented {
        label: name,
        options: &[tr("link.take"), tr("link.auto"), tr("link.give")],
        selected: Flow::ALL.iter().position(|way| *way == flow).unwrap_or(0),
    };
    let ways = spawn_segmented(commands, &ways, font.clone());
    commands
        .entity(ways)
        .insert((Ways(of), ChildOf(part)))
        .observe(
            move |change: On<SegmentChange>, mut client: Option<ResMut<RenetClient>>| {
                let flow = Flow::ALL[change.index];
                send(&mut client, &ShipMsg::SetFlow { of, flow });
            },
        );
    if of == Flowing::Energy {
        commands.spawn((
            Figure::Power,
            text("", theme::font_s(), theme::muted(), font),
            ChildOf(part),
        ));
    }
}

/// The items of the side `rank`: a click sends a stack of one across, or all of it with Shift.
fn fill_side(
    commands: &mut Commands,
    list: Entity,
    rank: usize,
    items: &[ItemId],
    materials: &MaterialResource,
    font: &Handle<Font>,
) {
    commands.entity(list).despawn_related::<Children>();
    let to_near = rank == 1;
    for &item in items {
        let name = item_name(item);
        let row = commands
            .spawn((
                Sendable { item, to_near },
                button(name, ButtonVariant::Default, font.clone()),
                ChildOf(list),
                observe(
                    |press: On<Activate>,
                     sent: Query<&Sendable>,
                     keys: Res<ButtonInput<KeyCode>>,
                     mut client: Option<ResMut<RenetClient>>| {
                        let Ok(&Sendable { item, to_near }) = sent.get(press.entity) else {
                            return;
                        };
                        let all = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
                        let nb = if all { u32::MAX } else { A_STACK };
                        let item = Some(item);
                        send(&mut client, &ShipMsg::Carry { item, nb, to_near });
                    },
                ),
            ))
            .insert(Node {
                border: UiRect::all(px(theme::bevel_width())),
                padding: UiRect::axes(px(theme::space_s()), px(theme::space_xs())),
                align_items: AlignItems::Center,
                column_gap: px(theme::space_s()),
                ..default()
            })
            .id();
        let icon = commands.spawn(item_icon(item, ICON, materials)).id();
        commands.entity(row).insert_children(0, &[icon]);
        commands.spawn((
            Figure::Count(rank, item),
            text("", theme::font_m(), theme::text(), font),
            Node {
                flex_grow: 1.0,
                justify_content: JustifyContent::FlexEnd,
                ..default()
            },
            TextLayout::justify(Justify::Right),
            ChildOf(row),
        ));
    }
}

/// What the figures of the screen tell now.
fn write_figures(
    screen: Res<LinkScreen>,
    mut figures: Query<(&Figure, &mut Text)>,
    mut gauges: Query<(&Gauge, &mut ProgressBar)>,
) {
    let Some(view) = &screen.view else { return };
    let tank = |of: Flowing, rank: usize| {
        let side = &view.sides[rank];
        match of {
            Flowing::Energy => (side.energy, side.energy_room),
            Flowing::Ergol => (side.ergol, side.ergol_room),
        }
    };
    for (figure, mut text) in &mut figures {
        let said = match *figure {
            Figure::Slots(rank) => {
                let side = &view.sides[rank];
                if side.slots == 0 {
                    tr("link.no_hold").to_string()
                } else {
                    let slots = [
                        ("used", &side.used as &dyn std::fmt::Display),
                        ("of", &side.slots),
                    ];
                    trf("link.slots", &slots)
                }
            }
            Figure::Count(rank, item) => view.sides[rank]
                .items
                .iter()
                .find(|(held, _)| *held == item)
                .map_or_else(String::new, |(_, nb)| nb.to_string()),
            Figure::Tank(of, rank) => {
                let (held, room) = tank(of, rank);
                let unit = if of == Flowing::Energy { " kJ" } else { "" };
                if room == 0 {
                    tr("link.none").to_string()
                } else {
                    format!("{held} / {room}{unit}")
                }
            }
            Figure::Power => {
                let kilowatts = view.power.unsigned_abs() / 1000;
                let said = match view.power {
                    1.. => "link.receives",
                    0 => "link.still",
                    _ => "link.gives",
                };
                trf(said, &[("power", &kilowatts)])
            }
            Figure::Carrying => match &view.carrying {
                None => tr("link.carries_nothing").to_string(),
                Some(carrying) => {
                    let held = &view.sides[usize::from(carrying.to_near)].items;
                    let left: u32 = held
                        .iter()
                        .filter(|(item, _)| carrying.item.is_none_or(|wanted| wanted == *item))
                        .map(|(_, nb)| nb)
                        .sum();
                    let left = left.min(carrying.left);
                    let what = carrying
                        .item
                        .map_or_else(|| tr("link.everything"), item_name);
                    trf("link.carries", &[("item", &what), ("left", &left)])
                }
            },
        };
        if text.0 != said {
            text.0 = said;
        }
    }
    for (gauge, mut bar) in &mut gauges {
        let (held, room) = tank(gauge.0, gauge.1);
        let full = held as f32 / room.max(1) as f32;
        if bar.0 != full {
            bar.0 = full;
        }
    }
}

/// Shows the ways chosen by another player, or turned down by the server.
fn show_flows(
    mut commands: Commands,
    screen: Res<LinkScreen>,
    ways: Query<(Entity, &Ways)>,
    children: Query<&Children>,
    segments: Query<(&Segment, Has<Checked>)>,
    mut told: Local<Option<[Flow; 2]>>,
) {
    let now = screen.view.as_ref().map(|view| [view.energy, view.ergol]);
    if *told == now {
        return;
    }
    *told = now;
    for (group, of) in &ways {
        let Some([energy, ergol]) = now else { return };
        let flow = match of.0 {
            Flowing::Energy => energy,
            Flowing::Ergol => ergol,
        };
        let index = Flow::ALL.iter().position(|way| *way == flow).unwrap_or(0);
        select_segment(&mut commands, group, index, &children, &segments);
    }
}
