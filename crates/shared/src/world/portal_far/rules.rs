//! The rules of the far shot of the portal gun (`docs/rfcs/portal-far.md`, section 7): how far it
//! reaches under the rule of the world, and the charge it takes in survival.
//!
//! A far shot takes one charge of the gun that fires it, but in creative; a near shot is free. A
//! gun is charged from the electricity network: shot into a battery within reach, it plugs in
//! and fills from the energy the battery holds, a charge for `CHARGE_MJ`, up to `MAX_CHARGES`,
//! and shoots no portal. Its charges are on its stack (`ItemType::Charged`), so that they go with
//! it and are saved with it; a gun never charged holds none.

use crate::players::blocks::PORTAL_GUN_REACH;
use crate::players::Player;
use crate::world::power::specs::MJ_PER_KJ;
use crate::world::power::PowerKind;
use crate::world::{ChunkMap, ItemId, ItemStack, ItemType, WorldRules};
use bevy::math::IVec3;

/// The most charges a portal gun holds.
pub const MAX_CHARGES: u32 = 8;
/// The energy of a charge, in mJ: a battery full (400 kJ) fills a gun, and a combustion
/// generator at full power makes one in about half a minute.
pub const CHARGE_MJ: u64 = 50 * MJ_PER_KJ;
/// The least time between two far shots of one colour of a player, in world ticks: each one
/// traces thousands of blocks and makes the chunks where it ends. One fired sooner is refused
/// (`FarRefusal::TooSoon`) and takes no charge.
pub const SHOT_INTERVAL_TICKS: u64 = crate::TICKS_PER_SECOND;
/// The reach a server of the network's games starts with (`WorldRules::portal_gun_reach`): the
/// near shot's, so that their maps keep their walls unless their pack says otherwise.
pub const NETWORK_REACH: u32 = PORTAL_GUN_REACH as u32;

/// How far along its path a far shot may land under `rules` (`WorldRules::portal_gun_reach`):
/// `None` when the gun shoots no far shot, only as near as it always did.
pub fn far_reach(rules: &WorldRules) -> Option<f32> {
    match rules.portal_gun_reach {
        0 => Some(f32::INFINITY),
        reach if reach as f32 <= PORTAL_GUN_REACH => None,
        reach => Some(reach as f32),
    }
}

/// The charges `stack` holds: those of a portal gun, none for one never charged; `None` for any
/// other item.
pub fn charges(stack: &ItemStack) -> Option<u32> {
    if stack.item_id != ItemId::PortalGun {
        return None;
    }
    Some(match stack.item_type {
        ItemType::Charged { charges } => charges,
        _ => 0,
    })
}

/// Whether `player` may fire a far shot with what its `slot` holds: in creative, or with a charge
/// left in the gun there.
pub fn has_charge(player: &Player, slot: u32) -> bool {
    player.game_mode.is_creative()
        || player
            .inventory
            .inner
            .get(&slot)
            .and_then(charges)
            .is_some_and(|charges| charges > 0)
}

/// Takes one charge from the gun in `slot` of `player` for a far shot; none in creative.
pub fn spend_charge(player: &mut Player, slot: u32) {
    if player.game_mode.is_creative() {
        return;
    }
    let Some(stack) = player.inventory.inner.get_mut(&slot) else {
        return;
    };
    if let Some(charges) = charges(stack).filter(|&charges| charges > 0) {
        stack.item_type = ItemType::Charged {
            charges: charges - 1,
        };
    }
}

/// Gives back to `player` the charge a far shot fired with the gun in `slot` took, when the
/// shot was refused for no fault of its own (`FarRefusal::Unloaded`): to that gun if it is still
/// there, else to the first gun it carries with room for one; none in creative, nor to a gun
/// full.
pub fn refund_charge(player: &mut Player, slot: u32) {
    if player.game_mode.is_creative() {
        return;
    }
    let room = |stack: &ItemStack| charges(stack).is_some_and(|charges| charges < MAX_CHARGES);
    let inventory = &mut player.inventory.inner;
    let slot = match inventory.get(&slot) {
        Some(stack) if room(stack) => slot,
        _ => {
            let mut slots: Vec<u32> = inventory
                .iter()
                .filter(|(_, stack)| room(stack))
                .map(|(slot, _)| *slot)
                .collect();
            slots.sort_unstable();
            let Some(&first) = slots.first() else {
                return;
            };
            first
        }
    };
    if let Some(stack) = inventory.get_mut(&slot) {
        let held = charges(stack).unwrap_or(0);
        stack.item_type = ItemType::Charged { charges: held + 1 };
    }
}

/// Whether a battery stands at `cell` of `world`, which a gun shot into plugs in to.
pub fn is_battery(world: &ChunkMap, cell: IVec3) -> bool {
    world
        .get_block(cell)
        .is_some_and(|block| block.id.power() == Some(PowerKind::Battery))
}

/// Charges the gun in `slot` of `player` from the battery at `battery`: as many charges as the
/// gun has room for and the battery's energy pays, which it loses. Returns how many.
pub fn charge_from(player: &mut Player, slot: u32, world: &mut ChunkMap, battery: IVec3) -> u32 {
    if !is_battery(world, battery) {
        return 0;
    }
    let Some(stack) = player.inventory.inner.get_mut(&slot) else {
        return 0;
    };
    let Some(held) = charges(stack) else {
        return 0;
    };
    let Some(cell) = world.power_cell_mut(battery) else {
        return 0;
    };
    let paid = u32::try_from(cell.energy / CHARGE_MJ).unwrap_or(u32::MAX);
    let added = MAX_CHARGES.saturating_sub(held).min(paid);
    if added == 0 {
        return 0;
    }
    cell.energy -= u64::from(added) * CHARGE_MJ;
    stack.item_type = ItemType::Charged {
        charges: held + added,
    };
    added
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::players::game_mode::GameMode;
    use crate::world::power::PowerCell;
    use crate::world::BlockId;

    const SLOT: u32 = 0;
    const BATTERY: IVec3 = IVec3::new(0, 1, 0);

    fn holding(gun: ItemType, mode: GameMode) -> Player {
        let mut player = Player::new(
            1,
            "Shooter".into(),
            bevy::math::Vec3::ZERO,
            bevy::transform::components::Transform::IDENTITY,
        );
        player.game_mode = mode;
        player.inventory.inner.insert(
            SLOT,
            ItemStack {
                item_id: ItemId::PortalGun,
                item_type: gun,
                nb: 1,
            },
        );
        player
    }

    fn held_charges(player: &Player) -> u32 {
        charges(&player.inventory.inner[&SLOT]).unwrap()
    }

    /// A world with a battery holding `energy`.
    fn battery(energy: u64) -> ChunkMap {
        let mut world = ChunkMap::with_loaded_region(IVec3::ZERO, IVec3::splat(15));
        world.fill_box(BATTERY, BATTERY, BlockId::Battery);
        world.insert_power_cell(
            BATTERY,
            PowerCell {
                energy,
                ..Default::default()
            },
        );
        world
    }

    #[test]
    fn no_far_shot_up_to_the_near_reach_and_no_limit_at_zero() {
        let mut rules = WorldRules::default();
        assert_eq!(far_reach(&rules), Some(f32::INFINITY));
        rules.portal_gun_reach = NETWORK_REACH;
        assert_eq!(far_reach(&rules), None);
        rules.portal_gun_reach = 1;
        assert_eq!(far_reach(&rules), None);
        rules.portal_gun_reach = NETWORK_REACH * 4;
        assert!(far_reach(&rules).is_some_and(|reach| reach > PORTAL_GUN_REACH));
    }

    #[test]
    fn a_far_shot_spends_a_charge_in_survival_and_none_in_creative() {
        let mut survival = holding(ItemType::Charged { charges: 1 }, GameMode::Survival);
        assert!(has_charge(&survival, SLOT));
        spend_charge(&mut survival, SLOT);
        assert_eq!(held_charges(&survival), 0);
        assert!(!has_charge(&survival, SLOT));

        let never_charged = holding(ItemType::Generic, GameMode::Survival);
        assert!(!has_charge(&never_charged, SLOT));

        let mut creative = holding(ItemType::Generic, GameMode::Creative);
        assert!(has_charge(&creative, SLOT));
        spend_charge(&mut creative, SLOT);
        assert_eq!(held_charges(&creative), 0);
        assert!(has_charge(&creative, SLOT));
    }

    #[test]
    fn a_battery_fills_a_gun_with_what_its_energy_pays_and_loses_it() {
        // a charge and a half: one charge, half a charge left in the battery
        let mut world = battery(CHARGE_MJ * 3 / 2);
        let mut player = holding(ItemType::Generic, GameMode::Survival);
        assert_eq!(charge_from(&mut player, SLOT, &mut world, BATTERY), 1);
        assert_eq!(held_charges(&player), 1);
        assert_eq!(world.power_cell(BATTERY).unwrap().energy, CHARGE_MJ / 2);
        // what is left pays for no charge
        assert_eq!(charge_from(&mut player, SLOT, &mut world, BATTERY), 0);
        assert_eq!(held_charges(&player), 1);
    }

    #[test]
    fn a_gun_fills_no_more_than_it_holds() {
        let plenty = CHARGE_MJ * u64::from(MAX_CHARGES) * 2;
        let mut world = battery(plenty);
        let mut player = holding(ItemType::Charged { charges: 1 }, GameMode::Survival);
        assert_eq!(
            charge_from(&mut player, SLOT, &mut world, BATTERY),
            MAX_CHARGES - 1
        );
        assert_eq!(held_charges(&player), MAX_CHARGES);
        let left = world.power_cell(BATTERY).unwrap().energy;
        assert_eq!(left, plenty - u64::from(MAX_CHARGES - 1) * CHARGE_MJ);
        assert_eq!(charge_from(&mut player, SLOT, &mut world, BATTERY), 0);
        assert_eq!(world.power_cell(BATTERY).unwrap().energy, left);
    }

    #[test]
    fn only_a_battery_charges_and_only_a_gun() {
        let mut world = battery(CHARGE_MJ * 4);
        let mut player = holding(ItemType::Generic, GameMode::Survival);
        assert_eq!(charge_from(&mut player, SLOT, &mut world, IVec3::ZERO), 0);
        player.inventory.inner.get_mut(&SLOT).unwrap().item_id = ItemId::Stick;
        assert_eq!(charge_from(&mut player, SLOT, &mut world, BATTERY), 0);
        assert_eq!(world.power_cell(BATTERY).unwrap().energy, CHARGE_MJ * 4);
    }
}
