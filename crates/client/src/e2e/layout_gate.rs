//! Bevy's layout and stacking of the UI run only in the frames where something they read
//! changed (`ui::widgets::layout_gate`): what they leave is what a full layout would.

use bevy::prelude::*;
use bevy::ui::{ContentSize, UiGlobalTransform, UiStack};

use super::harness::{Harness, Options};
use super::seed::GameFolder;
use crate::ui::widgets::parked::ParkWhileHidden;

/// What the layout and the stack left on the nodes `tree`: each one's computed node and
/// transform, and their order in the stack.
#[derive(PartialEq, Debug)]
struct Output {
    nodes: Vec<(Entity, Option<ComputedNode>, Option<UiGlobalTransform>)>,
    stacked: Vec<Entity>,
}

fn output(world: &World, tree: &[Entity]) -> Output {
    let alive: Vec<Entity> = tree
        .iter()
        .copied()
        .filter(|e| world.get_entity(*e).is_ok())
        .collect();
    Output {
        nodes: alive
            .iter()
            .map(|&e| {
                (
                    e,
                    world.get::<ComputedNode>(e).copied(),
                    world.get::<UiGlobalTransform>(e).cloned(),
                )
            })
            .collect(),
        stacked: world
            .resource::<UiStack>()
            .uinodes
            .iter()
            .copied()
            .filter(|e| alive.contains(e))
            .collect(),
    }
}

/// Runs a frame in which every node of `tree` is laid out and stacked again, as if each had
/// changed.
fn full_pass(h: &mut Harness, tree: &[Entity]) {
    let world = h.world_mut();
    for &entity in tree {
        if let Ok(mut node) = world.get_entity_mut(entity) {
            node.get_mut::<Node>().unwrap().set_changed();
            node.get_mut::<ZIndex>().unwrap().set_changed();
        }
    }
    h.frames(1);
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_ui_laid_out_only_on_a_change_matches_a_full_layout_after_each_kind_of_change() {
    // a window whose scale is not 1, as a large one, where a node never laid out differs
    let mut h = Harness::start(
        GameFolder::new(),
        Options {
            width: 1920,
            height: 1080,
            ..Options::default()
        },
    );
    h.frames(20);
    let world = h.world_mut();
    let mut spawn = |bundle: (Node, ZIndex)| world.spawn(bundle).id();
    let fixed = |width, height| Node {
        width: px(width),
        height: px(height),
        ..default()
    };
    let root = spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(10),
            top: px(10),
            width: px(300),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        ZIndex(0),
    ));
    let a = spawn((fixed(100, 20), ZIndex(0)));
    let b = spawn((fixed(30, 30), ZIndex(0)));
    let scroll = spawn((
        Node {
            height: px(40),
            overflow: Overflow::scroll_y(),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        ZIndex(0),
    ));
    let tall = spawn((fixed(50, 200), ZIndex(0)));
    let panel = spawn((
        Node {
            flex_direction: FlexDirection::Column,
            ..default()
        },
        ZIndex(0),
    ));
    let inner = spawn((fixed(10, 10), ZIndex(0)));
    let label = world.spawn((Text::new("one"), ZIndex(0))).id();
    world.entity_mut(panel).insert(ParkWhileHidden);
    world
        .entity_mut(root)
        .add_children(&[a, label, scroll, panel, b]);
    world.entity_mut(scroll).add_child(tall);
    world.entity_mut(panel).add_child(inner);
    let mut tree = vec![root, a, b, scroll, tall, panel, inner, label];
    h.frames(3);

    // a still frame lays nothing out again: what the layout wrote is left as it is
    let stale = Vec2::splat(-1.0);
    let world = h.world_mut();
    world
        .get_mut::<ComputedNode>(a)
        .unwrap()
        .bypass_change_detection()
        .size = stale;
    h.frames(1);
    assert_eq!(
        h.world().get::<ComputedNode>(a).unwrap().size(),
        stale,
        "the UI was laid out in a frame where nothing changed: the gate is open or gone"
    );
    full_pass(&mut h, &tree);

    type Step = Box<dyn Fn(&mut World, &mut Vec<Entity>)>;
    let steps: Vec<(&str, Step)> = vec![
        (
            "a node's style",
            Box::new(move |w, _| {
                w.get_mut::<Node>(a).unwrap().width = px(150);
            }),
        ),
        (
            "a text",
            Box::new(move |w, _| {
                w.get_mut::<Text>(label).unwrap().0 = "one two three four".into();
            }),
        ),
        (
            "a transform",
            Box::new(move |w, _| {
                *w.get_mut::<UiTransform>(b).unwrap() =
                    UiTransform::from_translation(Val2::px(5.0, 7.0));
            }),
        ),
        (
            "a scroll",
            Box::new(move |w, _| {
                w.get_mut::<ScrollPosition>(scroll).unwrap().0 = Vec2::new(0.0, 25.0);
            }),
        ),
        (
            "an outline",
            Box::new(move |w, _| {
                w.entity_mut(a)
                    .insert(Outline::new(px(2), px(3), Color::WHITE));
            }),
        ),
        (
            "a z-index",
            Box::new(move |w, _| {
                *w.get_mut::<ZIndex>(a).unwrap() = ZIndex(5);
            }),
        ),
        (
            "a node moved",
            Box::new(move |w, _| {
                w.entity_mut(b).insert(ChildOf(scroll));
            }),
        ),
        (
            "a node made a root",
            Box::new(move |w, _| {
                w.entity_mut(b).remove::<ChildOf>();
            }),
        ),
        (
            "a node despawned",
            Box::new(move |w, _| {
                w.entity_mut(label).despawn();
            }),
        ),
        (
            "a node spawned",
            Box::new(move |w, tree| {
                let spawned = w.spawn((fixed(20, 20), ZIndex(0), ChildOf(root))).id();
                tree.push(spawned);
            }),
        ),
        (
            "a panel parked",
            Box::new(move |w, _| {
                *w.get_mut::<Visibility>(panel).unwrap() = Visibility::Hidden;
            }),
        ),
        (
            "a text spawned into a parked panel",
            Box::new(move |w, tree| {
                let text = w
                    .spawn((Text::new("parked"), ZIndex(0), ChildOf(panel)))
                    .id();
                tree.push(text);
            }),
        ),
        (
            "a panel shown",
            Box::new(move |w, _| {
                *w.get_mut::<Visibility>(panel).unwrap() = Visibility::Inherited;
            }),
        ),
    ];
    for (change, step) in steps {
        step(h.world_mut(), &mut tree);
        // a panel is parked after the layout of the frame that hides it
        h.frames(2);
        let gated = output(h.world(), &tree);
        full_pass(&mut h, &tree);
        assert_eq!(
            gated,
            output(h.world(), &tree),
            "after {change}, the layout or the stack differs from a full one"
        );
        if change == "a text spawned into a parked panel" {
            // a text never laid out is not measured again in each frame, which would lay the
            // whole UI out again in each frame
            let text = *tree.last().unwrap();
            let measured = h.world().entity(text).get_ref::<ContentSize>().unwrap();
            let measured = measured.last_changed();
            h.frames(3);
            let again = h.world().entity(text).get_ref::<ContentSize>().unwrap();
            assert_eq!(
                again.last_changed(),
                measured,
                "the parked text is measured again"
            );
        }
    }
}
