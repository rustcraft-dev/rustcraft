//! A touch shorter than a frame still presses the button it lands on. Picking clicks what the
//! pointer was over in the frame before: a finger that lands and lifts between two frames, as a
//! quick tap does while a frame is long (a world loading behind the menus), was over nothing
//! then. Its button would take the press and never the click, nor the release. So the end of such
//! a touch waits for the next frame.

use bevy::{
    ecs::message::MessageCursor,
    picking::{
        pointer::{PointerAction, PointerId, PointerInput},
        PickingSystems,
    },
    prelude::*,
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        First,
        end_in_a_later_frame.in_set(PickingSystems::PostInput),
    );
}

/// Keeps for the next frame the end of each touch that began in this one, and what the same
/// finger did after it.
fn end_in_a_later_frame(
    inputs: Option<ResMut<Messages<PointerInput>>>,
    mut cursor: Local<MessageCursor<PointerInput>>,
    mut held: Local<Vec<PointerInput>>,
) {
    let Some(mut inputs) = inputs else {
        return;
    };
    let mut frame = std::mem::take(&mut *held);
    let late = !frame.is_empty();
    frame.extend(cursor.read(&inputs).cloned());
    let (now, later) = split(frame);
    if late || !later.is_empty() {
        // what is left of the frame before was read in it
        inputs.clear();
        inputs.write_batch(now);
        cursor.clear(&inputs);
    }
    *held = later;
}

/// The inputs of a frame, and those that wait for the next one, each in their order.
fn split(frame: Vec<PointerInput>) -> (Vec<PointerInput>, Vec<PointerInput>) {
    let mut landed: Vec<PointerId> = Vec::new();
    let (mut now, mut later) = (Vec::new(), Vec::<PointerInput>::new());
    for input in frame {
        let finger = input.pointer_id;
        let waits = finger.is_touch()
            && match input.action {
                PointerAction::Release(_) | PointerAction::Cancel => landed.contains(&finger),
                _ => false,
            };
        // Android gives the next finger the id of the last one lifted
        if waits || later.iter().any(|input| input.pointer_id == finger) {
            later.push(input);
            continue;
        }
        if matches!(input.action, PointerAction::Press(_)) {
            landed.push(finger);
        }
        now.push(input);
    }
    (now, later)
}
