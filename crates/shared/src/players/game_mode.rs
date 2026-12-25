//! The game modes, and the health of a player in survival.

use serde::{Deserialize, Serialize};

use crate::{
    messages::PlayerId,
    world::{giants::GiantBlow, MobKind},
};

/// What a player may do. Append only: it travels in `PlayerStateView`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GameMode {
    /// The player has health, can die and cannot fly.
    #[default]
    Survival,
    /// The player takes no damage and can fly.
    Creative,
    /// As survival, but the player neither breaks nor places blocks: the maps of the official
    /// network. It still uses doors, levers, buttons and the blocks of the mods.
    Adventure,
    /// The player flies through the blocks, unseen by the others, and touches nothing: it
    /// neither breaks, places nor uses blocks, strikes, is struck or picks items up
    /// (`/spectator`).
    Spectator,
}

impl GameMode {
    /// Every mode, in the order of the enum.
    pub const ALL: [GameMode; 4] = [
        GameMode::Survival,
        GameMode::Creative,
        GameMode::Adventure,
        GameMode::Spectator,
    ];

    /// The modes a world may give its players by default (`--game-mode`): not the spectator's,
    /// which a player takes for itself.
    pub const WORLD_DEFAULTS: [GameMode; 3] =
        [GameMode::Survival, GameMode::Creative, GameMode::Adventure];

    /// The names `/gamemode` takes, in the order of `ALL`: its usage lists them.
    pub const NAMES: [&'static str; GameMode::ALL.len()] = {
        let mut names = [""; GameMode::ALL.len()];
        let mut at = 0;
        while at < names.len() {
            names[at] = Self::ALL[at].name();
            at += 1;
        }
        names
    };

    /// The name the `/gamemode` command takes.
    pub const fn name(self) -> &'static str {
        match self {
            GameMode::Survival => "survival",
            GameMode::Creative => "creative",
            GameMode::Adventure => "adventure",
            GameMode::Spectator => "spectator",
        }
    }

    pub fn from_name(name: &str) -> Option<GameMode> {
        Self::ALL
            .into_iter()
            .find(|mode| mode.name().eq_ignore_ascii_case(name))
    }

    pub fn can_fly(self) -> bool {
        matches!(self, GameMode::Creative | GameMode::Spectator)
    }

    pub fn takes_damage(self) -> bool {
        matches!(self, GameMode::Survival | GameMode::Adventure)
    }

    /// Whether the player always flies, through the blocks, and touches nothing of the world:
    /// the spectator.
    pub fn is_spectator(self) -> bool {
        self == GameMode::Spectator
    }

    /// Whether the player changes the world: breaks and places blocks, pours and fills buckets,
    /// lights fires, shoots portals, tills, plants. The client's prediction and the server
    /// read it alike.
    pub fn may_build(self) -> bool {
        matches!(self, GameMode::Survival | GameMode::Creative)
    }

    /// Whether items come out of the item browser's catalog.
    pub fn is_creative(self) -> bool {
        self == GameMode::Creative
    }
}

/// Health of a player in full health: 10 hearts of 2 points.
pub const MAX_HEALTH: u32 = 20;

/// A fall of up to this many blocks does no harm.
pub const SAFE_FALL_DISTANCE: f32 = 3.0;

/// Ticks between two points of health a living player gets back by itself: 4 seconds.
pub const REGENERATION_TICKS: u64 = 80;

/// The points of health a fall of `distance` blocks takes: one per block beyond
/// `SAFE_FALL_DISTANCE`, so that a fall of 23 blocks kills a player in full health.
pub fn fall_damage(distance: f32) -> u32 {
    (distance - SAFE_FALL_DISTANCE).round().max(0.0) as u32
}

/// The points of health a landing after a fall of `distance` blocks takes from a player under a
/// jump boost of `jump_boost`: a jump boost lets fall from as high as it lets jump.
pub fn landing_damage(distance: f32, jump_boost: u8) -> u32 {
    let boost = f32::from(jump_boost) * crate::players::effects::JUMP_BOOST_PER_LEVEL;
    fall_damage(distance - boost)
}

/// The blocks a fall would have to last to end at `speed` blocks/s under `GRAVITY`: what an
/// impact at that speed hurts as (`impact_damage`).
pub fn impact_height(speed: f32) -> f32 {
    speed * speed / (2.0 * -crate::players::constants::GRAVITY)
}

/// The points of health hitting something at `speed` blocks/s takes, a glider's landing or its
/// crash into a wall: as much as the fall that ends at that speed (`impact_height`). A landing
/// at a glide's sink rate does not hurt; a crash at full speed kills.
pub fn impact_damage(speed: f32) -> u32 {
    fall_damage(impact_height(speed))
}

/// Ticks after a hit during which a player ignores the next ones: half a second.
pub const INVULNERABILITY_TICKS: u32 = 10;

/// Ticks after a hit by a mob during which a deadly fall is put on the mob: 3 seconds.
pub const THROWN_OFF_TICKS: u32 = 60;

/// What hurts a player. It is neither sent nor saved: the death cause it leads to is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageSource {
    /// It landed after a fall of more than `SAFE_FALL_DISTANCE` blocks.
    Fall,
    /// It fell below the bottom of the world.
    Void,
    /// It ran out of air with its eyes in a liquid.
    Drowning,
    /// It is burning.
    Fire,
    /// It is in lava.
    Lava,
    /// It has no food left.
    Starvation,
    /// A mob of this kind hit it.
    Mob(MobKind),
    /// An arrow of this player hit it.
    Arrow(PlayerId),
    /// A poison runs in its blood (`effects::EffectKind::Poison`).
    Poison,
    /// A blow of this player hit it (`server::mob::combat`, while `WorldRules::pvp`).
    Player(PlayerId),
    /// It flew into a wall too fast, gliding (`movement::MovementOutcome::crashed`).
    Crash,
    /// A blast hit it (`world::explosion`): a TNT's, or a mod's.
    Blast,
    /// A spell of this player hit it (`spells`).
    Spell(PlayerId),
    /// A giant of this kind hit it with this blow (`server::mob::giants`).
    Giant(MobKind, GiantBlow),
    /// A vehicle hit it (`server::vehicles::ram`).
    Vehicle,
    /// It ran out of air in the void, where there is none to breathe (`air::Breath::Vacuum`).
    Suffocation,
    /// The vehicle it was aboard crashed (`server::vehicles::crash`).
    VehicleCrash,
}

impl DamageSource {
    /// Whether the source hurts a player who was just hit: the void and hunger do not wait.
    pub fn pierces_invulnerability(self) -> bool {
        matches!(
            self,
            DamageSource::Void | DamageSource::Starvation | DamageSource::Poison
        )
    }

    /// Whether armour absorbs a share of it: the blows and the throws of the mobs, the
    /// arrows, fire and lava. Not what comes from within or leaves nothing to stop, drowning, hunger and the
    /// void, nor a fall: metal does not soften a landing.
    pub fn is_absorbed_by_armour(self) -> bool {
        matches!(
            self,
            DamageSource::Mob(_)
                | DamageSource::Arrow(_)
                | DamageSource::Player(_)
                | DamageSource::Fire
                | DamageSource::Lava
                | DamageSource::Blast
                | DamageSource::Spell(_)
                | DamageSource::Giant(..)
        )
    }
}

/// Why a player died, for the death screen. Append only: it travels in `PlayerStateView`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathCause {
    Fall,
    /// It fell below the bottom of the world.
    Void,
    Drowning,
    Fire,
    Lava,
    Starvation,
    /// A mob of this kind hit it last.
    Mob(MobKind),
    /// It fell to its death within `THROWN_OFF_TICKS` of a hit by a mob of this kind.
    ThrownOff(MobKind),
    /// An arrow of this player hit it last.
    Shot(PlayerId),
    /// A poison, which in the game never kills by itself.
    Poison,
    /// A blow of this player hit it last.
    Slain(PlayerId),
    /// It flew into a wall too fast, gliding.
    Crash,
    /// A blast got it: a TNT's, or a mod's.
    BlownUp,
    /// A spell of this player got it.
    Spellbound(PlayerId),
    /// A blow of a giant of this kind got it.
    Giant(MobKind, GiantBlow),
    /// A vehicle ran it over.
    RunOver,
    /// It ran out of air in the void.
    Suffocated,
    /// The vehicle it was aboard crashed.
    VehicleCrash,
}

impl DeathCause {
    /// The cause of a death by `source`, `thrown_by` the mob that hit the player within the
    /// last `THROWN_OFF_TICKS`, if any.
    pub fn of(source: DamageSource, thrown_by: Option<MobKind>) -> DeathCause {
        match (source, thrown_by) {
            (DamageSource::Fall, Some(kind)) => DeathCause::ThrownOff(kind),
            (DamageSource::Fall, None) => DeathCause::Fall,
            (DamageSource::Void, _) => DeathCause::Void,
            (DamageSource::Drowning, _) => DeathCause::Drowning,
            (DamageSource::Fire, _) => DeathCause::Fire,
            (DamageSource::Lava, _) => DeathCause::Lava,
            (DamageSource::Starvation, _) => DeathCause::Starvation,
            (DamageSource::Mob(kind), _) => DeathCause::Mob(kind),
            (DamageSource::Arrow(shooter), _) => DeathCause::Shot(shooter),
            (DamageSource::Poison, _) => DeathCause::Poison,
            (DamageSource::Player(striker), _) => DeathCause::Slain(striker),
            (DamageSource::Crash, _) => DeathCause::Crash,
            (DamageSource::Blast, _) => DeathCause::BlownUp,
            (DamageSource::Spell(caster), _) => DeathCause::Spellbound(caster),
            (DamageSource::Giant(kind, blow), _) => DeathCause::Giant(kind, blow),
            (DamageSource::Vehicle, _) => DeathCause::RunOver,
            (DamageSource::Suffocation, _) => DeathCause::Suffocated,
            (DamageSource::VehicleCrash, _) => DeathCause::VehicleCrash,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::MobKind;

    #[test]
    fn a_fall_hurts_one_point_per_block_beyond_three() {
        assert_eq!(fall_damage(0.0), 0);
        assert_eq!(fall_damage(1.3), 0);
        assert_eq!(fall_damage(3.0), 0);
        assert_eq!(fall_damage(3.4), 0);
        // A drop of 4 blocks is measured a little over 4
        assert_eq!(fall_damage(4.001), 1);
        assert_eq!(fall_damage(10.0), 7);
        assert_eq!(
            fall_damage(SAFE_FALL_DISTANCE + MAX_HEALTH as f32),
            MAX_HEALTH
        );
    }

    #[test]
    fn an_impact_hurts_as_the_fall_that_ends_at_its_speed() {
        // A glide sinks a few blocks a second: its landing does not hurt
        assert_eq!(impact_damage(3.0), 0);
        assert_eq!(impact_damage(-3.0), 0);
        // The speed of a fall of 10 blocks, sqrt(2 * 30 * 10)
        assert_eq!(impact_damage(600f32.sqrt()), fall_damage(10.0));
        // A glide at full speed into a wall kills
        assert!(impact_damage(60.0) >= MAX_HEALTH);
    }

    #[test]
    fn modes_are_found_by_their_names() {
        for mode in GameMode::ALL {
            assert_eq!(GameMode::from_name(mode.name()), Some(mode));
        }
        assert_eq!(GameMode::from_name("CREATIVE"), Some(GameMode::Creative));
        assert_eq!(GameMode::from_name("Adventure"), Some(GameMode::Adventure));
        assert_eq!(GameMode::from_name("foo"), None);
        assert!(GameMode::Creative.can_fly() && !GameMode::Survival.can_fly());
        assert!(GameMode::Spectator.can_fly() && !GameMode::Spectator.takes_damage());
        assert!(!GameMode::Spectator.may_build() && !GameMode::Spectator.is_creative());
        assert!(!GameMode::Adventure.can_fly() && GameMode::Adventure.takes_damage());
        assert!(!GameMode::Adventure.may_build() && GameMode::Survival.may_build());
    }

    #[test]
    fn a_fall_after_a_mob_hit_is_put_on_the_mob() {
        assert_eq!(
            DeathCause::of(DamageSource::Fall, Some(MobKind::Goat)),
            DeathCause::ThrownOff(MobKind::Goat)
        );
        // The mob only takes the fall
        assert_eq!(
            DeathCause::of(DamageSource::Void, Some(MobKind::Goat)),
            DeathCause::Void
        );
        assert_eq!(
            DeathCause::of(DamageSource::Mob(MobKind::Fox), Some(MobKind::Goat)),
            DeathCause::Mob(MobKind::Fox)
        );
    }
}
