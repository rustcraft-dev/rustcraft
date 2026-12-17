//! What the local player holds, does and aims at, as the touch controls need it: what a tap and a
//! long press stand for, and the buttons that are of use now.

use bevy::ecs::system::SystemParam;
use bevy::math::bounding::Aabb3d;
use bevy::prelude::*;
use shared::players::accessories::AccessoryMove;
use shared::players::{
    blocks::aim, hunger::EAT_MS, inventory::OFFHAND_SLOT, melee, Player, ViewMode,
};
use shared::vehicles::{aboard, flight};
use shared::world::{aabb_ray_hit, CombatStyle, ItemId, MobKind, BREAK_PROGRESS_FULL};

use super::ActiveInput;
use crate::camera::staging::{Spectating, SpectatorCamera, WatchMode};
use crate::camera::CameraController;
use crate::mob::Mob;
use crate::player::hand::power;
use crate::player::CurrentPlayerMarker;
use crate::ui::hud::hotbar::Hotbar;
use crate::world::ClientWorldMap;

/// How far a creature slows the view of a player who shoots, in blocks.
const SHOT_REACH: f32 = 40.0;
/// The fall, in blocks, from which a roll at the landing is worth its button.
const ROLL_FALL: f32 = 3.0;
/// How far from a ship its power and the mirror of its building have their buttons, in blocks.
const SHIP_REACH: f32 = 6.0;

/// What stands under the crosshair, within the reach of a blow and before any block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Player,
    /// A creature a right click does something with: it trades, is ridden, fed, shorn...
    Friendly(MobKind),
    /// Any other.
    Creature,
}

/// Where the player sits or rides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    /// A chair, a mount, a boat: sneaking gets off.
    Passenger,
    /// The helm of a vehicle: jump rises, the key to fly down sinks.
    Helm,
    /// The helm of a ship flown as in space: it rolls, locks on a body, looks aside too.
    Ship,
}

/// The player, for the touch controls, as of this frame; the default out of the game.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Situation {
    pub main: Option<ItemId>,
    pub off: Option<ItemId>,
    /// Whether the fights are duels of crossing blades, where the weapons guard.
    pub crossed: bool,
    pub target: Option<Target>,
    /// Whether the crosshair is on a creature, no player, within the reach of what is held.
    pub on_creature: bool,
    pub flying: bool,
    pub can_fly: bool,
    pub seat: Option<Seat>,
    /// Whether the player is aboard a ship, or close enough to build on it.
    pub near_ship: bool,
    /// Whether a press of the slide and roll key would slide, roll or dodge now.
    pub slides: bool,
    pub jetpack: bool,
    pub first_person: bool,
    /// Whether the rules have everyone aim with the crosshair (`WorldRules::finger_aiming`).
    pub crosshair_only: bool,
    /// Whether the player watches a round, and whether its keys fly the camera or pass through.
    pub watching: bool,
    /// Whether the photo camera is at the eye.
    pub viewfinder: bool,
    /// How far what the player holds a button for is, from 0 to 1: the food eaten, the bow drawn,
    /// the blow charged, the block broken.
    pub progress: Option<f32>,
}

/// What `read_situation` reads of the game.
#[derive(SystemParam)]
pub(super) struct Eyes<'w, 's> {
    player: Query<'w, 's, (&'static Player, &'static Transform), With<CurrentPlayerMarker>>,
    camera:
        Query<'w, 's, &'static Transform, (With<CameraController>, Without<CurrentPlayerMarker>)>,
    mobs: Query<
        'w,
        's,
        (&'static Mob, &'static Transform),
        (Without<CameraController>, Without<CurrentPlayerMarker>),
    >,
    others: Query<'w, 's, &'static Player, Without<CurrentPlayerMarker>>,
    hotbar: Query<'w, 's, &'static Hotbar>,
    world: Option<Res<'w, ClientWorldMap>>,
    view_mode: Option<Res<'w, ViewMode>>,
    viewfinder: Option<Res<'w, crate::photo::Viewfinder>>,
    spectating: Option<Res<'w, Spectating>>,
    spectator: Option<Res<'w, SpectatorCamera>>,
}

/// Reads the situation of the player while the fingers play.
pub(super) fn read_situation(
    active: Res<ActiveInput>,
    eyes: Eyes,
    mut situation: ResMut<Situation>,
) {
    let now = if active.is_touch() {
        eyes.situation().unwrap_or_default()
    } else {
        Situation::default()
    };
    situation.set_if_neq(now);
}

impl Eyes<'_, '_> {
    fn situation(&self) -> Option<Situation> {
        let (player, at) = self.player.single().ok()?;
        let selected = self.hotbar.single().map_or(0, |hotbar| hotbar.selected);
        let item = |slot| player.inventory.inner.get(&slot).map(|stack| stack.item_id);
        let main = item(selected);
        let crossed = player.combat == CombatStyle::Crossed;
        let class = melee::WeaponClass::of(main);
        let (target, on_creature, broken) = self.aimed(player, at.translation, main);
        let seat = self.seat(player);
        let walks = seat.is_none() && !player.is_flying && !player.is_gliding;
        Some(Situation {
            main,
            off: item(OFFHAND_SLOT),
            crossed,
            target,
            on_creature,
            flying: player.is_flying,
            can_fly: player.game_mode.can_fly(),
            seat,
            near_ship: player.deck.is_some()
                || self.world.as_ref().is_some_and(|world| {
                    let mut near = world.blocks.vehicles().near(player.position, SHIP_REACH);
                    near.any(|(_, vehicle)| flight::is_ship(vehicle))
                }),
            slides: walks
                && (player.footwork.sliding
                    || (player.is_sprinting && player.may(AccessoryMove::Slide))
                    || (player.fall_distance > ROLL_FALL && player.may(AccessoryMove::Roll))
                    || (crossed
                        && class.melee()
                        && !player.forbidden_moves.forbids(AccessoryMove::Slide))),
            jetpack: player.may(AccessoryMove::Jetpack),
            first_person: self
                .view_mode
                .as_ref()
                .is_some_and(|mode| mode.is_first_person()),
            crosshair_only: player.forbidden_moves.finger_aiming,
            watching: self
                .spectating
                .as_ref()
                .is_some_and(|spectating| spectating.0.is_some())
                || self
                    .spectator
                    .as_ref()
                    .is_some_and(|spectator| spectator.mode != WatchMode::Own),
            viewfinder: self
                .viewfinder
                .as_ref()
                .is_some_and(|viewfinder| viewfinder.raised()),
            progress: if player.eat_ms > 0 {
                Some(player.eat_ms as f32 / EAT_MS as f32)
            } else if player.bow_draw_ms > 0 {
                Some(power(player, main))
            } else if player.fencing.charging() {
                Some(player.fencing.charge_progress())
            } else {
                broken
            },
        })
    }

    fn seat(&self, player: &Player) -> Option<Seat> {
        let world = &self.world.as_ref()?.blocks;
        if let Some(id) = aboard::helm_of(player, world) {
            let ship = world
                .vehicles()
                .get(id)
                .is_some_and(|vehicle| flight::flown_free(world, vehicle, true));
            return Some(if ship { Seat::Ship } else { Seat::Helm });
        }
        (player.riding.is_some() || player.sitting.is_some()).then_some(Seat::Passenger)
    }

    /// What the crosshair is on within the reach of a blow, before the block aimed at, which a
    /// left click strikes (`player::interactions`), and whether it is on a creature that what is
    /// held reaches, for the help of the aim; and how far the block aimed at is broken.
    fn aimed(
        &self,
        player: &Player,
        at: Vec3,
        main: Option<ItemId>,
    ) -> (Option<Target>, bool, Option<f32>) {
        let (Ok(camera), Some(world), Some(view_mode)) = (
            self.camera.single(),
            self.world.as_deref(),
            self.view_mode.as_deref(),
        ) else {
            return (None, false, None);
        };
        let look = view_mode.look(camera);
        let eye = match *view_mode {
            ViewMode::FirstPerson => look.translation,
            ViewMode::ThirdPerson | ViewMode::ThirdPersonFront => at,
        };
        let (origin, direction) = (eye, look.forward().as_vec3());
        let distance = |hitbox: &Aabb3d| {
            aabb_ray_hit(hitbox, &origin, &direction, &direction.recip())
                .map(|(hit, _)| hit.distance(origin))
        };
        let block = aim(&world.blocks, &look, &at, *view_mode, main);
        let broken = block
            .as_ref()
            .map(|target| {
                f32::from(target.block.breaking_progress) / f32::from(BREAK_PROGRESS_FULL)
            })
            .filter(|&broken| broken > 0.0);
        let block = block.and_then(|target| distance(&target.bbox));
        let riding = player.riding.as_ref().map(|riding| riding.mob);
        let mob = self
            .mobs
            .iter()
            .filter(|(mob, _)| {
                !mob.kind.is_projectile() && mob.school.is_none() && Some(mob.id) != riding
            })
            .filter_map(|(mob, at)| {
                let size = mob.kind.size() * mob.scale;
                let hit = distance(&Aabb3d::new(at.translation, size / 2.0))?;
                Some((hit, mob))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let other = self
            .others
            .iter()
            .filter(|other| !other.is_dead())
            .filter_map(|other| {
                let size = Vec3::new(other.width, other.height, other.width);
                distance(&Aabb3d::new(other.position, size / 2.0))
            })
            .min_by(f32::total_cmp);
        let before_the_block = |hit: f32| block.is_none_or(|block| hit < block);
        let reach = melee::reach(main);
        let help = if shoots(main) { SHOT_REACH } else { reach };
        let mob_first = |hit: f32| other.is_none_or(|other| hit < other);
        let on_creature = mob
            .as_ref()
            .is_some_and(|&(hit, _)| hit <= help && before_the_block(hit) && mob_first(hit));
        let struck = |hit: f32| hit <= reach && before_the_block(hit);
        let target = match (mob, other) {
            (Some((hit, mob)), _) if struck(hit) && mob_first(hit) => {
                Some(if uses(player, mob, main) {
                    Target::Friendly(mob.kind)
                } else {
                    Target::Creature
                })
            }
            (_, Some(hit)) if struck(hit) => Some(Target::Player),
            _ => None,
        };
        (target, on_creature, broken)
    }
}

/// Whether `item` hits from afar: the view slows on a creature as far as it goes.
pub fn shoots(item: Option<ItemId>) -> bool {
    item.is_some_and(|item| {
        shared::players::bow::full_draw_ms(item).is_some()
            || shared::players::spells::is_staff(item)
    })
}

/// Whether a right click of `player` holding `held` does something with `mob`
/// (`server::mob::combat::interact`), and a blow is not what a tap on it asks for.
fn uses(player: &Player, mob: &Mob, held: Option<ItemId>) -> bool {
    let kind = mob.kind;
    let mine = mob.owner.as_deref() == Some(player.name.as_str());
    let armed = melee::WeaponClass::of(held).melee();
    kind.is_villager()
        || kind.is_vehicle()
        || kind.is_dummy() && !armed
        || kind.is_scripted() && !kind.is_hostile() && !armed
        || mine && (kind.is_mount() && mob.saddled || kind.sits())
        || held.is_some_and(|item| kind.eats(item))
        || !armed && (kind == MobKind::Sheep || mob.leash.is_some())
        || match held {
            Some(ItemId::Bucket) => kind == MobKind::Cow,
            Some(ItemId::Saddle) => mine && kind.is_steed(),
            Some(ItemId::Lead) => kind.is_leashable(),
            Some(ItemId::Chest) => mine && kind.carries_chest(),
            Some(item) => mine && item.horse_armour().is_some(),
            None => false,
        }
}
