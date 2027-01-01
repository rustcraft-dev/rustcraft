//! What a quarter does in the live world, and the quarters as the gameplay runs them.

use rustcraft_modapi::{
    BlockEvent, BlockPos, Intent, ItemUseEvent, MobId, MobKind, MobUseEvent, MobView, PlayerId,
    TickEvent, UseEvent,
};

/// What a quarter does in the live world: the hooks of a `rustcraft_modapi::Gameplay`, every one
/// of them doing nothing by default.
///
/// A quarter asks for what it handles of the `Registry` when it is made, `every` aside: the pack
/// has one pace, [`Life::tick`]'s. An event goes to every quarter, whichever asked for it: a
/// hook looks at the block, the item, the mob or the place first, and leaves those of others.
/// The names a quarter gives (blocks, items, mobs, commands, places) start with `abyss_`.
pub trait Life {
    /// The creatures of the quarter that `/abyss_summon` puts in the world.
    fn creatures(&self) -> &'static [&'static str] {
        &[]
    }

    /// Called every 4 ticks (`common::life::THINK_TICKS`), with the server's tick.
    fn tick(&mut self, now: u64) {
        let _ = now;
    }

    /// What each of `mobs`, all of `kind`, is to do; none for a kind of others.
    fn think(&mut self, kind: MobKind, mobs: &[MobView]) -> Option<Vec<(MobId, Intent)>> {
        let _ = (kind, mobs);
        None
    }

    fn use_block(&mut self, event: UseEvent) {
        let _ = event;
    }

    fn use_item(&mut self, event: ItemUseEvent) {
        let _ = event;
    }

    fn use_mob(&mut self, event: MobUseEvent) {
        let _ = event;
    }

    fn random_ticks(&mut self, events: &[TickEvent]) {
        let _ = events;
    }

    fn block_broken(&mut self, event: BlockEvent) {
        let _ = event;
    }

    fn block_placed(&mut self, event: BlockEvent) {
        let _ = event;
    }

    fn player_joined(&mut self, player: PlayerId) {
        let _ = player;
    }

    fn player_left(&mut self, player: PlayerId) {
        let _ = player;
    }

    fn player_died(&mut self, player: PlayerId, killer: Option<PlayerId>) {
        let _ = (player, killer);
    }

    fn player_respawned(&mut self, player: PlayerId) {
        let _ = player;
    }

    /// Runs the command `/name`; none for one of others.
    fn command(
        &mut self,
        name: &str,
        args: &[String],
        player: PlayerId,
    ) -> Option<Result<String, String>> {
        let _ = (name, args, player);
        None
    }

    /// The place `place` of the world nearest to `from`, both in blocks of the world; none for a
    /// place of others.
    fn locate(&mut self, place: &str, from: BlockPos) -> Option<BlockPos> {
        let _ = (place, from);
        None
    }

    /// What it keeps with the world (`rustcraft_modapi::state::to_bytes`), at most 64 KiB: the
    /// whole pack has 1 MiB. Nothing, by default.
    fn save(&self) -> Vec<u8> {
        Vec::new()
    }

    /// Takes what [`Life::save`] gave, here or in an older version of the quarter.
    fn load(&mut self, state: &[u8]) {
        let _ = state;
    }
}

/// The lives of the quarters, each with the name of its quarter, as the gameplay runs them.
pub struct Lives(pub Vec<(&'static str, Box<dyn Life>)>);

impl Lives {
    /// Gives `event` to every quarter.
    pub fn each(&mut self, mut event: impl FnMut(&mut dyn Life)) {
        for (_, life) in &mut self.0 {
            event(life.as_mut());
        }
    }

    /// The answer of the first quarter that has one.
    pub fn first<R>(&mut self, mut ask: impl FnMut(&mut dyn Life) -> Option<R>) -> Option<R> {
        self.0.iter_mut().find_map(|(_, life)| ask(life.as_mut()))
    }

    /// The creatures of every quarter.
    pub fn creatures(&self) -> Vec<&'static str> {
        self.0
            .iter()
            .flat_map(|(_, life)| life.creatures())
            .copied()
            .collect()
    }

    /// What each quarter that keeps something keeps, with its name.
    pub fn save(&self) -> Vec<(String, Vec<u8>)> {
        self.0
            .iter()
            .map(|(name, life)| (name.to_string(), life.save()))
            .filter(|(_, state)| !state.is_empty())
            .collect()
    }

    /// Gives each quarter what was kept under its name; what no quarter kept is dropped.
    pub fn load(&mut self, states: &[(String, Vec<u8>)]) {
        for (name, life) in &mut self.0 {
            if let Some((_, state)) = states.iter().find(|(kept, _)| kept == name) {
                life.load(state);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::saved;

    /// A quarter that counts its ticks, and keeps their number.
    #[derive(Default)]
    struct Clock(u8);

    impl Life for Clock {
        fn tick(&mut self, _: u64) {
            self.0 += 1;
        }

        fn locate(&mut self, place: &str, _: BlockPos) -> Option<BlockPos> {
            let y = i32::from(self.0);
            (place == "abyss_clock").then_some(BlockPos { x: 0, y, z: 0 })
        }

        fn save(&self) -> Vec<u8> {
            vec![self.0]
        }

        fn load(&mut self, state: &[u8]) {
            self.0 = state[0];
        }
    }

    /// A quarter that does nothing.
    struct Empty;

    impl Life for Empty {}

    fn height(lives: &mut Lives, place: &str) -> Option<i32> {
        let from = BlockPos { x: 0, y: 0, z: 0 };
        lives.first(|life| life.locate(place, from)).map(|at| at.y)
    }

    #[test]
    fn what_a_quarter_keeps_comes_back_to_it_wherever_it_stands_in_the_list() {
        let mut lives = Lives(vec![
            ("empty", Box::new(Empty)),
            ("clock", Box::<Clock>::default()),
        ]);
        for now in 0..3 {
            lives.each(|life| life.tick(now));
        }
        assert_eq!(height(&mut lives, "abyss_clock"), Some(3));
        assert_eq!(height(&mut lives, "elsewhere"), None);

        let bytes = saved::join(vec![7, 7], lives.save());
        let (abyss, states) = saved::split(&bytes);
        assert_eq!(abyss, [7, 7]);
        let mut later = Lives(vec![
            ("clock", Box::<Clock>::default()),
            ("new", Box::new(Empty)),
        ]);
        later.load(&states);
        assert_eq!(height(&mut later, "abyss_clock"), Some(3));
    }
}
