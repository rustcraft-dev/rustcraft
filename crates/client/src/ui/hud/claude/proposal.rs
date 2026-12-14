//! The hologram of an edit Claude proposes (`ClaudeNews::Proposal`): each variant drawn where
//! the server says, side by side, its cells as translucent cubes on `CLAUDE_LAYER`, as the ghost
//! of a build is (`quest`). A new building shows in the colours of its blocks; a renovation in
//! red and green, what goes and what comes. A card in the top-right column names the variants,
//! the one chosen lit; the keys 1 to 3 choose one, Enter accepts it and Escape refuses them all
//! (`ClaudeOrder::Choose`), Escape then opening no pause menu.

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy_renet::RenetClient;
use shared::claude::{CellChange, ClaudeOrder, Proposal};

use super::builders::CLAUDE_ORANGE;
use super::{send_order, spawn_cut, text};
use crate::i18n::{tr, trf};
use crate::render_layers::CLAUDE_LAYER;
use crate::state::GameState;
use crate::ui::assets::FONT_PATH;
use crate::ui::hud::corner::TopRightColumn;
use crate::ui::hud::minimap::colors::MinimapColors;
use crate::ui::hud::UIMode;
use crate::ui::theme;

/// The width of the card, that of the quest card.
const WIDTH: f32 = 260.0;
/// How opaque the cubes of the variant chosen are, and those of the others.
const CHOSEN_ALPHA: f32 = 0.55;
const OTHER_ALPHA: f32 = 0.22;
/// What comes, and what goes, in a renovation.
const COMES: Color = Color::srgb(0.35, 0.9, 0.45);
const GOES: Color = Color::srgb(0.95, 0.3, 0.3);
/// The keys that choose a variant, in order.
const NUMBERS: [KeyCode; 3] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3];

/// The proposal the server told last, and the variant the player points at.
#[derive(Resource, Default)]
pub struct ClaudeProposal {
    pub proposal: Option<Proposal>,
    pub chosen: usize,
    /// Whether the cubes and the card stand for what it holds.
    drawn: bool,
}

impl ClaudeProposal {
    /// Takes the proposal the server told: a new one starts on its first variant.
    pub fn receive(&mut self, proposal: Option<Proposal>) {
        if proposal.as_ref().map(|p| p.id) != self.proposal.as_ref().map(|p| p.id) {
            self.chosen = 0;
        }
        self.proposal = proposal;
        self.drawn = false;
    }

    /// Points at the variant `index`, if there is one: whether it changed.
    pub fn point(&mut self, index: usize) -> bool {
        let count = self.proposal.as_ref().map_or(0, |p| p.variants.len());
        if index < count && index != self.chosen {
            self.chosen = index;
            self.drawn = false;
            return true;
        }
        false
    }
}

/// A cube of the hologram of a proposal.
#[derive(Component)]
pub struct HologramBlock;

/// The card of a proposal.
#[derive(Component)]
pub struct ProposalCard;

/// A row of a variant on the card.
#[derive(Component)]
pub struct ProposalRow;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<ClaudeProposal>()
        .add_systems(OnExit(GameState::Game), |mut commands: Commands| {
            commands.insert_resource(ClaudeProposal::default());
        })
        .add_systems(
            Update,
            (
                answer_proposal.before(crate::ui::menus::pause::toggle_pause_menu),
                draw_proposal,
            )
                .chain()
                .after(super::receive_news)
                .run_if(in_state(GameState::Game)),
        );
}

/// The keys of a proposal shown while the player plays: 1 to 3 point at a variant, Enter
/// accepts it, Escape refuses them all (and opens no pause menu).
fn answer_proposal(
    mut proposal: ResMut<ClaudeProposal>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    ui_mode: Option<Res<UIMode>>,
    mut client: Option<ResMut<RenetClient>>,
) {
    let Some(id) = proposal.proposal.as_ref().map(|p| p.id) else {
        return;
    };
    if ui_mode.is_some_and(|mode| *mode != UIMode::Closed) {
        return;
    }
    for (index, key) in NUMBERS.iter().enumerate() {
        if keys.just_pressed(*key) {
            proposal.point(index);
        }
    }
    let accept = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter);
    let refuse = keys.just_pressed(KeyCode::Escape);
    if !accept && !refuse {
        return;
    }
    if refuse {
        keys.clear_just_pressed(KeyCode::Escape);
    }
    let variant = accept.then_some(proposal.chosen as u8);
    send_order(
        client.as_deref_mut(),
        &ClaudeOrder::Choose {
            proposal: id,
            variant,
        },
    );
    // the server takes it away too; until then, nothing more is chosen
    proposal.receive(None);
}

/// Draws the hologram and the card of the proposal, once it changed.
#[allow(clippy::too_many_arguments)]
fn draw_proposal(
    mut proposal: ResMut<ClaudeProposal>,
    blocks: Query<Entity, With<HologramBlock>>,
    cards: Query<Entity, With<ProposalCard>>,
    column: Option<Single<Entity, With<TopRightColumn>>>,
    colors: Option<Res<MinimapColors>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    if proposal.drawn {
        return;
    }
    proposal.drawn = true;
    for entity in blocks.iter().chain(cards.iter()) {
        commands.entity(entity).despawn();
    }
    let Some(shown) = proposal.proposal.as_ref() else {
        return;
    };
    let chosen = proposal.chosen;
    // the cubes
    let mesh = meshes.add(Cuboid::from_length(0.96));
    let wider = meshes.add(Cuboid::from_length(1.02));
    let layer = RenderLayers::layer(CLAUDE_LAYER);
    let mut cache: HashMap<([u8; 3], bool), Handle<StandardMaterial>> = HashMap::new();
    for (index, variant) in shown.variants.iter().enumerate() {
        let renovation = variant
            .cells
            .iter()
            .any(|cell| cell.change != CellChange::Added);
        let lit = index == chosen;
        let offset = IVec3::from_array(variant.offset);
        for cell in &variant.cells {
            let color = match (renovation, cell.change, cell.block) {
                (true, CellChange::Removed, _) => GOES,
                (true, _, _) => COMES,
                (false, _, Some(block)) => {
                    let [r, g, b] = colors.as_ref().map_or([200, 200, 200], |c| c.get(block));
                    Color::srgb_u8(r, g, b)
                }
                (false, _, None) => GOES,
            };
            let key = (color.to_srgba().to_u8_array_no_alpha(), lit);
            let material = cache
                .entry(key)
                .or_insert_with(|| {
                    let alpha = if lit { CHOSEN_ALPHA } else { OTHER_ALPHA };
                    materials.add(StandardMaterial {
                        base_color: color.with_alpha(alpha),
                        emissive: LinearRgba::from(color) * if lit { 0.35 } else { 0.1 },
                        unlit: true,
                        alpha_mode: AlphaMode::Blend,
                        ..default()
                    })
                })
                .clone();
            let at = (IVec3::from_array(cell.at) + offset).as_vec3() + Vec3::splat(0.5);
            let cube = if cell.change == CellChange::Removed {
                wider.clone()
            } else {
                mesh.clone()
            };
            commands.spawn((
                HologramBlock,
                Mesh3d(cube),
                MeshMaterial3d(material),
                Transform::from_translation(at),
                NotShadowCaster,
                layer.clone(),
                DespawnOnExit(GameState::Game),
            ));
        }
    }
    // the card
    let Some(column) = column else {
        return;
    };
    let font: Handle<Font> = assets.load(FONT_PATH);
    let card = commands
        .spawn((
            ProposalCard,
            Name::new("Claude's proposal"),
            Pickable::IGNORE,
            ChildOf(*column),
            Node {
                width: px(WIDTH),
                flex_direction: FlexDirection::Column,
                row_gap: px(theme::space_xs()),
                padding: UiRect::all(px(theme::space_s())),
                border: UiRect::left(px(3.0)),
                ..default()
            },
            BackgroundColor(theme::panel().with_alpha(0.85)),
            BorderColor::all(CLAUDE_ORANGE),
            DespawnOnExit(GameState::Game),
        ))
        .id();
    commands.spawn((
        Pickable::IGNORE,
        text(
            tr("claude.proposal.title"),
            font.clone(),
            theme::font_s(),
            CLAUDE_ORANGE,
        ),
        ChildOf(card),
    ));
    spawn_cut(
        &mut commands,
        card,
        &shown.about,
        (&font, theme::font_s(), theme::text()),
    );
    for (index, variant) in shown.variants.iter().enumerate() {
        let lit = index == chosen;
        let row = commands
            .spawn((
                ProposalRow,
                Pickable::IGNORE,
                Node {
                    padding: UiRect::axes(px(theme::space_xs()), px(2.0)),
                    ..default()
                },
                BackgroundColor(if lit {
                    CLAUDE_ORANGE.with_alpha(0.25)
                } else {
                    Color::NONE
                }),
                ChildOf(card),
            ))
            .id();
        let shade = if lit { theme::text() } else { theme::muted() };
        spawn_cut(
            &mut commands,
            row,
            &format!("{} · {}", index + 1, variant.label),
            (&font, theme::font_s(), shade),
        );
    }
    commands.spawn((
        Pickable::IGNORE,
        text(
            trf("claude.proposal.hint", &[("count", &shown.variants.len())]),
            font,
            theme::font_s() * 0.85,
            theme::muted(),
        ),
        ChildOf(card),
    ));
}
