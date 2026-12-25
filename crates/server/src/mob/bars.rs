//! The bar of the fights at each player: the Ember Mother's (`boss`), a guardian's (`guardians`)
//! and a giant's (`giants`). The client holds one bar, the last it was told
//! (`ServerToClientMessage::BossBar`), so what each of the three shows is kept here, and a player
//! near several fights is told one of them.

use bevy::platform::collections::HashMap;
use shared::messages::{BossBar, PlayerId, ServerToClientMessage};
use shared::players::Player;

/// Whose fight a bar is of: the first of them that shows one at a player is the one told.
#[derive(Clone, Copy, Debug)]
pub enum BarOf {
    Mother,
    Guardian,
    Giant,
}

#[derive(Debug, Default)]
pub struct FightBars {
    /// What each fight (`BarOf`) shows at each player.
    shown: [HashMap<PlayerId, BossBar>; 3],
    /// The bar each player was last told of.
    pub(super) told: HashMap<PlayerId, BossBar>,
}

impl FightBars {
    /// The fight `of` now shows `shown` at each of `players`: what to tell those whose bar
    /// changes by it.
    pub fn tell(
        &mut self,
        of: BarOf,
        players: &HashMap<PlayerId, Player>,
        shown: impl Fn(&Player) -> Option<BossBar>,
    ) -> Vec<(PlayerId, ServerToClientMessage)> {
        self.shown[of as usize] = players
            .iter()
            .filter_map(|(&id, player)| Some((id, shown(player)?)))
            .collect();
        self.told.retain(|id, _| players.contains_key(id));
        let mut messages = Vec::new();
        for &id in players.keys() {
            let bar = self.shown.iter().find_map(|bars| bars.get(&id).copied());
            if self.told.get(&id).copied() != bar {
                messages.push((id, ServerToClientMessage::BossBar(bar)));
                match bar {
                    Some(bar) => self.told.insert(id, bar),
                    None => self.told.remove(&id),
                };
            }
        }
        messages
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::MobKind;

    #[test]
    fn the_end_of_a_fight_leaves_the_bar_of_the_other_one_near_the_player() {
        let bar = |kind| BossBar {
            kind,
            health: 10,
            max_health: 20,
            size: None,
        };
        let fights = [
            (BarOf::Guardian, bar(MobKind::HollowKing)),
            (BarOf::Giant, bar(MobKind::Titan)),
        ];
        let players = HashMap::from([(1, Player::default())]);
        for [(ends, ended), (goes_on, left)] in [fights, [fights[1], fights[0]]] {
            // what the client shows: the last bar it was told
            let mut client = None;
            let mut bars = FightBars::default();
            for (of, shown) in [
                (goes_on, Some(left)),
                (ends, Some(ended)),
                (ends, None),
                (goes_on, Some(left)),
            ] {
                for (_, message) in bars.tell(of, &players, |_| shown) {
                    let ServerToClientMessage::BossBar(bar) = message else {
                        panic!("{message:?}");
                    };
                    client = bar;
                }
            }
            assert_eq!(client, Some(left), "{ends:?} ended");
        }
    }
}
