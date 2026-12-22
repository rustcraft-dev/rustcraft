//! The gate between the jobs of the cloud and the servers of the solo worlds: a world is never
//! read or replaced by a job while a server has it loaded, nor loaded while a job does.
//!
//! A job of a world starts only once no server has that world ([`WorldsLoaded`]), and a world is
//! prepared in the menus only once no job of it waits or runs (`CloudJobs::concerns`). Play waits
//! for the job of its world, but not for ever: past [`Stage::patience`] the world is taken from
//! the job ([`WorldGate::take`]), which then leaves the folder alone. The world is synced again
//! once it was played: the player is asked when the cloud's copy changed too.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use web_time::Duration;

use crate::network::prepare::{Backstage, DiscardedServers, PreparedWorld};
use crate::network::LocalServerHandle;

/// How long Play waits for the hub to tell what it keeps: a hub out of reach costs no more.
pub const ASKING_PATIENCE: Duration = Duration::from_secs(5);
/// How long Play waits for the cloud's copy of its world to come.
pub const DOWNLOAD_PATIENCE: Duration = Duration::from_secs(60);

/// What a job is waiting for, none of which touches its world's folder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    #[default]
    Asking,
    Downloading,
    /// The folder was read: the world can be played meanwhile.
    Uploading,
}

impl Stage {
    fn patience(self) -> Duration {
        match self {
            Stage::Asking => ASKING_PATIENCE,
            Stage::Downloading => DOWNLOAD_PATIENCE,
            Stage::Uploading => Duration::ZERO,
        }
    }
}

#[derive(Default)]
struct Hold {
    stage: Stage,
    /// The job reads or replaces the folder now.
    touched: bool,
    /// The world is played: the job may not touch its folder any more.
    taken: bool,
}

/// Who may touch the folder of the world of a job, shared with the job's thread.
#[derive(Clone, Default)]
pub struct WorldGate(Arc<Mutex<Hold>>);

/// The folder of a world held by its job, until dropped.
pub struct Touching(WorldGate);

impl Drop for Touching {
    fn drop(&mut self) {
        self.0.hold().touched = false;
    }
}

impl WorldGate {
    fn hold(&self) -> MutexGuard<'_, Hold> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Tells what the job waits for now.
    pub fn stage(&self, stage: Stage) {
        self.hold().stage = stage;
    }

    /// Holds the folder for the job; none once the world is played.
    pub fn touch(&self) -> Option<Touching> {
        let mut hold = self.hold();
        if hold.taken {
            return None;
        }
        hold.touched = true;
        drop(hold);
        Some(Touching(self.clone()))
    }

    /// Takes the world from the job for a player who waited for `waited`. False while the job
    /// holds the folder, or is worth waiting for.
    pub fn take(&self, waited: Duration) -> bool {
        let mut hold = self.hold();
        if hold.touched || (!hold.taken && waited < hold.stage.patience()) {
            return false;
        }
        hold.taken = true;
        true
    }
}

/// The solo worlds a server has loaded, or may still have.
#[derive(SystemParam)]
pub struct WorldsLoaded<'w> {
    local_server: Option<Res<'w, LocalServerHandle>>,
    prepared: Option<Res<'w, PreparedWorld>>,
    backstage: Option<Res<'w, Backstage>>,
    discarded: Option<Res<'w, DiscardedServers>>,
}

impl WorldsLoaded<'_> {
    /// Whether a server may have the world `name` loaded. The world of a server that is not one
    /// of the menus' is not known for sure (the last one may still be saving): it counts as any.
    pub fn may_have(&self, name: &str) -> bool {
        if self
            .prepared
            .as_ref()
            .is_some_and(|prepared| prepared.name == name)
            || self
                .discarded
                .as_ref()
                .is_some_and(|discarded| !discarded.0.is_empty())
        {
            return true;
        }
        let running = self
            .local_server
            .as_ref()
            .and_then(|server| server.0.as_ref().map(JoinHandle::is_finished))
            .is_some_and(|finished| !finished);
        match &self.backstage {
            Some(backstage) => backstage.is_leaving() || backstage.name == name,
            None => running,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_world_is_never_both_touched_by_its_job_and_played() {
        let gate = WorldGate::default();
        let touching = gate.touch().expect("no one plays it");
        assert!(!gate.take(Duration::MAX), "however long the player waited");
        drop(touching);
        assert!(gate.take(Duration::MAX));
        assert!(gate.touch().is_none(), "it is played");
    }

    #[test]
    fn a_player_waits_for_the_cloud_but_not_for_ever() {
        for stage in [Stage::Asking, Stage::Downloading] {
            let gate = WorldGate::default();
            gate.stage(stage);
            assert!(!gate.take(Duration::ZERO), "{stage:?}");
            assert!(gate.touch().is_some(), "{stage:?}: still the job's");
            assert!(gate.take(stage.patience()), "{stage:?}");
        }
        // the folder was read already: nothing to wait for
        let gate = WorldGate::default();
        gate.stage(Stage::Uploading);
        assert!(gate.take(Duration::ZERO));
    }
}
