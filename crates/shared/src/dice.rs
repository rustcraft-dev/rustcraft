//! The chance of the simulation. Every draw that touches a world is made through [`rng`], so that
//! a server started with a seed ([`seed`]) draws the same again: its journal keeps that seed, and
//! a rerun plays the same game (`docs/rfcs/reruns.md`).
//!
//! The dice are those of a thread. A server runs its systems one after the other on its own, and
//! a solo world's shares its process with a client that draws as it likes. The threads that make
//! chunks never draw here: how many of them there are, and which makes what, changes from a run to
//! the next.

use std::cell::{Cell, RefCell};

use rand::rngs::StdRng;
use rand::{RngCore, SeedableRng};

thread_local! {
    static SEEDED: RefCell<Option<StdRng>> = const { RefCell::new(None) };
    static DRAWN: Cell<u64> = const { Cell::new(0) };
}

/// Draws from `seed` on this thread from now on; from the machine with none, as a thread does
/// that never called this.
pub fn seed(seed: Option<u64>) {
    SEEDED.set(seed.map(StdRng::seed_from_u64));
    DRAWN.set(0);
}

/// How many draws this thread made since [`seed`]: two runs that drew differently have parted.
pub fn drawn() -> u64 {
    DRAWN.get()
}

/// The dice of this thread.
#[derive(Clone, Copy, Debug)]
pub struct Dice;

pub fn rng() -> Dice {
    Dice
}

fn with<T>(draw: impl FnOnce(&mut dyn RngCore) -> T) -> T {
    DRAWN.set(DRAWN.get() + 1);
    SEEDED.with_borrow_mut(|seeded| match seeded {
        Some(seeded) => draw(seeded),
        #[allow(clippy::disallowed_methods)] // the one place that draws from the machine
        None => draw(&mut rand::thread_rng()),
    })
}

impl RngCore for Dice {
    fn next_u32(&mut self) -> u32 {
        with(|rng| rng.next_u32())
    }

    fn next_u64(&mut self) -> u64 {
        with(|rng| rng.next_u64())
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        with(|rng| rng.fill_bytes(dest))
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand::Error> {
        with(|rng| rng.try_fill_bytes(dest))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::Rng;

    #[test]
    fn a_seed_draws_the_same_again_whatever_another_thread_draws() {
        let draws = || -> Vec<u32> { (0..64).map(|_| rng().gen_range(0..1000)).collect() };
        seed(Some(7));
        let first = draws();
        seed(Some(7));
        let other = std::thread::spawn(move || {
            seed(Some(8));
            draws()
        });
        assert_ne!(other.join().unwrap(), first);
        assert_eq!(draws(), first);
        seed(None);
    }
}
