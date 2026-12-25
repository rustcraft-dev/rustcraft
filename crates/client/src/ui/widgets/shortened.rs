//! A text cut to the room its box leaves it, ending with an ellipsis: a name that never wraps nor
//! pushes out what stands beside it.

use bevy::prelude::*;

/// What ends a text cut to its box.
const ELLIPSIS: char = '\u{2026}';

/// On a `Text` that stays on one line (`LineBreak::NoWrap`) and does not shrink, alone in a box
/// that does: the whole text, of which it shows as much as the box has room for.
#[derive(Component)]
pub struct Shortened {
    pub full: String,
    /// How wide the box was when the text was last cut to it.
    cut_to: f32,
}

impl Shortened {
    pub fn new(full: String) -> Self {
        Self { full, cut_to: 0.0 }
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, shorten.run_if(any_with_component::<Shortened>));
}

/// Cuts each text to its box. The layout says how wide the text is and how wide its box: a text
/// too wide loses the letters that do not fit, and a letter more until it does. A box wider than
/// when its text was cut has the whole of it back, to cut anew.
fn shorten(
    mut texts: Query<(&mut Text, &mut Shortened, &ComputedNode, &ChildOf)>,
    boxes: Query<&ComputedNode>,
) {
    for (mut text, mut shortened, node, parent) in &mut texts {
        let Ok(holder) = boxes.get(parent.parent()) else {
            continue;
        };
        let (width, room) = (node.size().x, holder.size().x);
        if width <= 0.0 || room <= 0.0 {
            continue;
        }
        if text.0 != shortened.full && room > shortened.cut_to + 0.5 {
            text.0.clone_from(&shortened.full);
            shortened.cut_to = room;
            continue;
        }
        if width <= room + 0.5 {
            continue;
        }
        let shown = text.0.trim_end_matches(ELLIPSIS).chars().count();
        if shown <= 1 {
            continue;
        }
        let fits = (shown as f32 * room / width).floor() as usize;
        let keep = fits.saturating_sub(1).clamp(1, shown - 1);
        let mut cut: String = shortened.full.chars().take(keep).collect();
        cut.push(ELLIPSIS);
        text.0 = cut;
        shortened.cut_to = room;
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn a_text_cut_to_its_box_comes_back_whole_in_a_wider_one() {
        let full = "The tower of the north gate";
        let mut world = World::new();
        let wide = |width: f32| ComputedNode {
            size: Vec2::new(width, 20.0),
            ..default()
        };
        let holder = world.spawn(wide(100.0)).id();
        let text = world
            .spawn((
                Text::new(full),
                Shortened::new(full.to_string()),
                wide(200.0),
                ChildOf(holder),
            ))
            .id();
        let shown = |world: &mut World| {
            world.run_system_once(shorten).unwrap();
            world.get::<Text>(text).unwrap().0.clone()
        };
        let cut = shown(&mut world);
        assert_ne!(cut, full);
        // as the layout measures the cut text
        world.entity_mut(text).insert(wide(90.0));
        assert_eq!(shown(&mut world), cut);
        world.entity_mut(holder).insert(wide(300.0));
        assert_eq!(shown(&mut world), full);
    }
}
