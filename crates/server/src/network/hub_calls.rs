//! The calls to the hub that the commands of the players make (`/party`, `/profile`,
//! `/workshop`, `/report`), each from a thread of its own, as the tick never waits for the hub:
//! a bounded number at once, of each player and of all, whatever the hub takes to answer. A call
//! that cannot start is an error for its player, never a panic of the server.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::Builder;

use bevy_renet::renet::ClientId;

/// The most calls of a player waiting for the hub at once: its screens and its group each ask
/// one at a time.
const MOST_PER_PLAYER: usize = 4;
/// The most calls of all the players waiting for the hub at once.
const MOST: usize = 32;

/// The calls waiting for the hub, by player.
#[derive(Clone, Default)]
pub struct HubCalls(Arc<Mutex<HashMap<ClientId, usize>>>);

/// A call that waits for the hub, counted until it is dropped.
struct Waiting {
    calls: HubCalls,
    client: ClientId,
}

impl Drop for Waiting {
    fn drop(&mut self) {
        let mut calls = self.calls.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(count) = calls.get_mut(&self.client) {
            *count -= 1;
            if *count == 0 {
                calls.remove(&self.client);
            }
        }
    }
}

impl HubCalls {
    /// Runs `call`, of the player `client`, on a thread of its own: an error, and nothing run,
    /// when too many wait already or when the thread cannot be made.
    pub fn start(
        &self,
        client: ClientId,
        call: impl FnOnce() + Send + 'static,
    ) -> Result<(), String> {
        let waiting = {
            let mut calls = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            let of_player = calls.get(&client).copied().unwrap_or(0);
            if of_player >= MOST_PER_PLAYER || calls.values().sum::<usize>() >= MOST {
                return Err("too many requests wait for the hub".to_string());
            }
            calls.insert(client, of_player + 1);
            Waiting {
                calls: self.clone(),
                client,
            }
        };
        spawn(move || {
            let _waiting = waiting;
            call();
        })
    }
}

/// Runs `work` on a thread of its own: an error when it cannot be made, where
/// `std::thread::spawn` would panic.
pub fn spawn(work: impl FnOnce() + Send + 'static) -> Result<(), String> {
    // the answer is on the tape
    if crate::journal::rerunning() {
        return Ok(());
    }
    spawn_with(Builder::new().name("hub call".to_string()), work)
}

fn spawn_with(thread: Builder, work: impl FnOnce() + Send + 'static) -> Result<(), String> {
    thread
        .spawn(work)
        .map(drop)
        .map_err(|err| format!("no thread to ask the hub: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    #[test]
    fn a_slow_hub_leaves_a_bounded_number_of_calls_waiting() {
        let calls = HubCalls::default();
        let (answer, answers) = channel::<()>();
        let answers = Arc::new(Mutex::new(answers));
        let ask = |client| {
            let answers = Arc::clone(&answers);
            // until the hub answers, which it does as `answer` is dropped
            calls.start(client, move || {
                let _ = answers.lock().map(|answers| answers.recv());
            })
        };
        let started = (0..100).filter(|_| ask(1).is_ok()).count();
        assert_eq!(started, MOST_PER_PLAYER);
        // the calls of a player do not refuse another's, until all have too many
        assert!(ask(2).is_ok());
        let others = (3..1_000).filter(|&client| ask(client).is_ok()).count();
        assert_eq!(started + 1 + others, MOST);
        drop(answer);
        // each call that ends makes room for another
        while !calls.0.lock().unwrap().is_empty() {
            std::thread::yield_now();
        }
        assert!(ask(1).is_ok());
    }

    /// More memory than there are addresses for the stack: the system refuses the thread.
    #[cfg(target_pointer_width = "64")]
    #[test]
    fn a_thread_the_system_refuses_is_an_error() {
        let thread = Builder::new().stack_size(1 << 48);
        assert!(spawn_with(thread, || {}).is_err());
    }
}
