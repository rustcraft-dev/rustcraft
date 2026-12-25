//! The visibility of an entity from a condition.

use bevy::prelude::*;

/// The visibility of a part shown or not.
pub(crate) fn shown_if(shown: bool) -> Visibility {
    if shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}
