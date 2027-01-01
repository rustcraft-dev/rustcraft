//! The state of the pack's gameplay: the abyss's, then each quarter's, apart from each other, so
//! that one that changes its layout loses its own state at most.

use rustcraft_modapi::state;
use serde::{Deserialize, Serialize};

/// What a state with quarters starts with. One without, which is the abyss's alone (and every
/// one saved before the quarters), starts with the length of a list that is always empty: a 0.
const MARK: &[u8] = b"quarters";

#[derive(Serialize, Deserialize)]
struct Saved {
    abyss: Vec<u8>,
    quarters: Vec<(String, Vec<u8>)>,
}

/// The state `abyss` of the abyss and those of the `quarters` that keep one, by name. With none,
/// it is the abyss's as it always was.
pub fn join(abyss: Vec<u8>, quarters: Vec<(String, Vec<u8>)>) -> Vec<u8> {
    if quarters.is_empty() {
        return abyss;
    }
    let mut bytes = MARK.to_vec();
    bytes.extend(state::to_bytes(&Saved { abyss, quarters }));
    bytes
}

/// The state of the abyss and those of the quarters in `bytes`, which [`join`] made or which a
/// world saved before the quarters.
pub fn split(bytes: &[u8]) -> (Vec<u8>, Vec<(String, Vec<u8>)>) {
    match bytes.strip_prefix(MARK) {
        Some(rest) => state::from_bytes::<Saved>(rest)
            .map_or_else(Default::default, |saved| (saved.abyss, saved.quarters)),
        None => (bytes.to_vec(), Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_without_quarters_is_the_abyss_s_as_it_was() {
        let before = vec![0, 1, 2, 3];
        assert_eq!(split(&before), (before.clone(), Vec::new()));
        assert_eq!(join(before.clone(), Vec::new()), before);
    }
}
