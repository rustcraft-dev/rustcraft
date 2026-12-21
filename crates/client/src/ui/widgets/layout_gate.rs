//! Bevy's layout, stacking and clipping of the UI, only in the frames where something they read
//! changed.
//!
//! Bevy lays out the UI (`ui_layout_system`), stacks it (`ui_stack_system`) and clips it
//! (`update_clipping_system`) by walking every node of every tree in each frame, about 1.2, 0.3
//! and 0.2 ms for the ~1,900 nodes of the HUD, although a still frame changes none: the walks
//! then write back what they found the frame before. Each runs here only when one of its inputs
//! changed since it last looked, and its output (the nodes' `ComputedNode`, `UiGlobalTransform`
//! and `CalculatedClip`, the `UiStack`) stays as the last run left it otherwise, which is what a
//! run would have written again.
//!
//! The inputs are those the systems read, from `bevy_ui` 0.19.1 (`layout/mod.rs`, `stack.rs`,
//! `update.rs`):
//! check them again on an update of Bevy. One scan of the nodes, just before the layout, notes for
//! each whether it has to run (`note_ui_changes`). Bevy does not allow a condition on a system
//! once added: `ui_layout_system` and `update_clipping_system` are taken out of `PostUpdate` and
//! added back, at the same place, with one; `ui_stack_system`, private to Bevy, is alone in its
//! set `UiSystems::Stack`, which takes the condition, and runs after the scan.
//!
//! A node moved by its `UiTransform` alone (a mark of the minimap, in every frame of a flight among
//! mobs) changes nothing Taffy computes: the layout reads the transform only to compose the
//! `UiGlobalTransform` of the node and of its descendants. When nothing else changed, the scan
//! composes them itself (`move_by_transforms`), as the layout would, and the layout does not run.
//!
//! A text written again is measured again, which changes its `ContentSize`, the measure Taffy
//! reads, even when the text keeps its size (the coordinates under the minimap, in every frame of
//! a flight). Bevy keeps the measure to itself: it is measured once more here (`note_text_sizes`),
//! as Bevy does, and a text whose measure gives one size at any width, the same as before, changes
//! nothing Taffy computes.
//!
//! An image node is measured again whenever its image changes (`bevy_ui_render` marks the node
//! changed when its asset is written: the minimap, drawn again at each column the player crosses,
//! about 30 times a second in a fast flight), with the same measure while the image keeps its
//! size. Its measure is made again here (`note_image_sizes`), as Bevy makes it, and one the same
//! as before changes nothing Taffy computes.

use bevy::{
    ecs::{
        entity::{EntityHashMap, EntityHashSet},
        schedule::ScheduleCleanupPolicy,
    },
    image::TRANSPARENT_IMAGE_HANDLE,
    math::Affine2,
    prelude::*,
    text::{ComputedTextBlock, FontCx, LayoutCx, LineBreak, RemSize, TextPipeline},
    ui::{
        ui_layout_system,
        update::update_clipping_system,
        widget::{NodeImageMode, TextUiReader},
        ComputedStackIndex, ComputedUiRenderTargetInfo, ContentSize, FixedNode, IgnoreScroll,
        LayoutConfig, OverrideClip, UiGlobalTransform, UiSystems, VisualBox,
    },
};

pub(super) fn plugin(app: &mut App) {
    // an app without Bevy's UI (a test of a menu's logic) has nothing to gate
    if !app.is_plugin_added::<bevy::ui::UiPlugin>() {
        return;
    }
    let removed = app.remove_systems_in_set(
        PostUpdate,
        ui_layout_system,
        ScheduleCleanupPolicy::RemoveSystemsOnly,
    );
    assert!(
        matches!(removed, Ok(1)),
        "Bevy's ui_layout_system has moved: {removed:?}"
    );
    let removed = app.remove_systems_in_set(
        PostUpdate,
        update_clipping_system,
        ScheduleCleanupPolicy::RemoveSystemsOnly,
    );
    assert!(
        matches!(removed, Ok(1)),
        "Bevy's update_clipping_system has moved: {removed:?}"
    );
    // `ui_layout_system` as `bevy_ui::UiPlugin` adds it, with a condition; the scan in the same
    // set runs after every system ordered before the layout, as a condition would
    app.init_resource::<UiChanges>()
        .init_resource::<Placed>()
        .init_resource::<TextSizes>()
        .add_systems(
            PostUpdate,
            (
                // after Bevy's measures (`UiSystems::Content`)
                note_text_sizes
                    .in_set(UiSystems::Layout)
                    .before(note_ui_changes),
                note_image_sizes
                    .in_set(UiSystems::Layout)
                    .after(note_text_sizes)
                    .before(note_ui_changes),
                note_ui_changes
                    .in_set(UiSystems::Layout)
                    .before(ui_layout_system),
                ui_layout_system
                    .in_set(UiSystems::Layout)
                    .run_if(|changes: Res<UiChanges>| changes.layout),
                // as `bevy_ui::UiPlugin` adds it
                update_clipping_system
                    .in_set(UiSystems::PostLayout)
                    .run_if(|changes: Res<UiChanges>| changes.clip),
            ),
        )
        .configure_sets(
            PostUpdate,
            UiSystems::Stack
                .after(note_ui_changes)
                .run_if(|changes: Res<UiChanges>| changes.stack),
        );
}

/// Whether the layout, the stack and the clipping have to run in this frame: something each
/// reads changed since the last scan.
///
/// The clipping (`update_clipping_system`, 0.18 ms a frame in a flight at a render distance of
/// 32, 2026-12-21) walks every tree as the layout does, and reads of each node its style, its
/// `ComputedNode` and `UiGlobalTransform`, which only the layout and the moves composed here
/// write, its children, and whether it has an `OverrideClip` or a `FixedNode`. Its output, the
/// nodes' `CalculatedClip`, is what a run would write again while none of those changed.
#[derive(Resource, Default)]
struct UiChanges {
    layout: bool,
    stack: bool,
    clip: bool,
}

// The scan looks at every node of the UI, and its ~1,900 nodes lie in ~1,300 archetypes
// (2026-12-18): a query costs mostly per archetype and per term of its filter, about 0.1 ms for
// the terms below. The components most nodes have (`Node` requires most of them) are tested in
// one query over all nodes (`Touched`), which visits each archetype once (a third less than one
// query for each thing read, 2026-12-21); the few nodes it finds are then told apart by the
// queries of each thing, entity by entity. The components few nodes have are in queries of their
// own, which visit their few archetypes only.

/// The nodes that changed, since the last scan, any of the components most nodes have that the
/// layout or the stack reads.
type Touched<'w, 's> = Query<
    'w,
    's,
    Entity,
    (
        With<Node>,
        Or<(
            Changed<Node>,
            Changed<ScrollPosition>,
            Changed<ComputedUiRenderTargetInfo>,
            Changed<ContentSize>,
            Changed<UiTransform>,
            Changed<ZIndex>,
            Changed<ChildOf>,
            Changed<Children>,
            Added<ComputedNode>,
        )>,
    ),
>;

/// The `UiTransform` each node's `UiGlobalTransform` was last composed with, by the layout or by
/// `move_by_transforms`: what a transform changed since is undone from it.
#[derive(Resource, Default)]
struct Placed(EntityHashMap<UiTransform>);

/// What `move_by_transforms` reads and writes: the nodes, their global transforms and children.
type Movable<'w, 's> = (
    Query<
        'w,
        's,
        (
            Option<&'static ComputedNode>,
            &'static ComputedUiRenderTargetInfo,
        ),
        With<Node>,
    >,
    Query<'w, 's, &'static mut UiGlobalTransform, With<Node>>,
    Query<'w, 's, &'static Children, With<Node>>,
);

/// The size of each text whose measure gives one size whatever the width it is given, as last
/// measured, the measure of each image node, as last made (`None`: none), and the texts and
/// images measured again in this frame the same as before.
#[derive(Resource, Default)]
struct TextSizes {
    fixed: EntityHashMap<Vec2>,
    images: EntityHashMap<Option<ImageMeasured>>,
    same: EntityHashSet,
}

/// What Bevy's measure of an image node is made of: the image's size in physical px and the box
/// it fills (`ImageMeasure`).
type ImageMeasured = (Vec2, VisualBox);

/// Measures again, as Bevy's `measure_text_system` did in this frame, each text it measured (whose
/// `ContentSize` changed), and notes those measured to the same size as before, at any width.
/// Taffy asks a text measured `min` wide at least and `max` wide at most (`TextMeasure`) for a
/// width between, at which it is laid out: when `min` and `max` are the same, nothing in it can
/// break (its least width is its whole line), and it is that size at any width. A text that
/// does not wrap is `max` at any width (`FixedMeasure`).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn note_text_sizes(
    mut sizes: ResMut<TextSizes>,
    mut texts: Query<
        (
            Entity,
            &TextLayout,
            &mut ComputedTextBlock,
            &ComputedUiRenderTargetInfo,
        ),
        (With<Node>, With<Text>, Changed<ContentSize>),
    >,
    fonts: Res<Assets<Font>>,
    mut reader: TextUiReader,
    mut pipeline: ResMut<TextPipeline>,
    mut font_system: ResMut<FontCx>,
    mut layout_cx: ResMut<LayoutCx>,
    rem_size: Res<RemSize>,
) {
    sizes.same.clear();
    for (entity, layout, mut computed, target) in &mut texts {
        // the same call as Bevy's, on the same text: it leaves the block as Bevy's left it
        let measured = pipeline.create_text_measure(
            entity,
            &fonts,
            reader.iter(entity),
            target.scale_factor(),
            layout,
            computed.bypass_change_detection(),
            &mut font_system,
            &mut layout_cx,
            target.logical_size(),
            *rem_size,
        );
        let fixed = measured.ok().and_then(|measure| {
            (layout.linebreak == LineBreak::NoWrap || measure.min == measure.max)
                .then_some(measure.max)
        });
        let before = match fixed {
            Some(size) => sizes.fixed.insert(entity, size),
            None => sizes.fixed.remove(&entity),
        };
        if fixed.is_some() && before == fixed {
            sizes.same.insert(entity);
        }
    }
}

/// Makes again, as Bevy's `update_image_content_size_system` did in this frame, the measure of
/// each image node it measured (whose `ContentSize` changed), and notes those measured the same
/// as before: an image of the same size, in the same box, at the same scale. Bevy sets the
/// measure of an image in `NodeImageMode::Auto` from its rect, its atlas' or its texture's size,
/// and takes it off any other (and off the transparent default).
#[allow(clippy::type_complexity)]
fn note_image_sizes(
    mut sizes: ResMut<TextSizes>,
    images: Query<
        (Entity, &ImageNode, &ComputedUiRenderTargetInfo),
        (With<Node>, Without<Text>, Changed<ContentSize>),
    >,
    textures: Res<Assets<Image>>,
    atlases: Res<Assets<TextureAtlasLayout>>,
) {
    for (entity, image, target) in &images {
        let measured = if matches!(image.image_mode, NodeImageMode::Auto)
            && image.image.id() != TRANSPARENT_IMAGE_HANDLE.id()
        {
            let size = image.rect.map(|rect| rect.size().as_uvec2()).or_else(|| {
                match &image.texture_atlas {
                    Some(atlas) => atlas.texture_rect(&atlases).map(|rect| rect.size()),
                    None => textures.get(&image.image).map(Image::size),
                }
            });
            // without a size, Bevy leaves the measure as it was: unknown here
            let Some(size) = size else {
                sizes.images.remove(&entity);
                continue;
            };
            Some((size.as_vec2() * target.scale_factor(), image.visual_box))
        } else {
            None
        };
        if sizes.images.insert(entity, measured) == Some(measured) {
            sizes.same.insert(entity);
        }
    }
}

/// The nodes whose `UiTransform` changed since the last scan.
type Moved<'w, 's> =
    Query<'w, 's, (Entity, &'static UiTransform), (With<Node>, Changed<UiTransform>)>;

/// Notes what changed since the last scan. The layout reads a node's style, measure, scroll or
/// target (window size, scale), its transform, outline or rounding, its children, its parent, a
/// node added, given back its `ComputedNode` (`ParkWhileHidden`) or removed. The stack reads the
/// z-indices and the trees: a node added, parked or removed, moved, its children changed. A
/// change of transforms alone is applied here, without the layout (`move_by_transforms`).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn note_ui_changes(
    (mut changes, touched): (ResMut<UiChanges>, Touched),
    (mut placed, transformed, mut movable): (ResMut<Placed>, Moved, Movable),
    (mut sizes, measured): (
        ResMut<TextSizes>,
        Query<Entity, (With<Node>, Changed<ContentSize>)>,
    ),
    // read by both
    trees: Query<(), (With<Node>, Or<(Changed<ChildOf>, Added<ComputedNode>)>)>,
    parents: Query<(), (With<Node>, Changed<Children>)>,
    // by the layout
    laid_out: Query<
        (),
        (
            With<Node>,
            Or<(
                Changed<Node>,
                Changed<ScrollPosition>,
                Changed<ComputedUiRenderTargetInfo>,
            )>,
        ),
    >,
    styled: Query<
        (),
        (
            With<Node>,
            Or<(
                Changed<Outline>,
                Changed<LayoutConfig>,
                Changed<IgnoreScroll>,
            )>,
        ),
    >,
    // by the stack
    stacked: Query<(), (With<Node>, Changed<ZIndex>)>,
    global: Query<(), Changed<GlobalZIndex>>,
    ui_nodes: Query<(), With<Node>>,
    mut removed_nodes: RemovedComponents<Node>,
    mut removed_stacked: RemovedComponents<ComputedStackIndex>,
    mut removed_z: RemovedComponents<ZIndex>,
    mut removed_global_z: RemovedComponents<GlobalZIndex>,
    (mut removed_parents, mut removed_children): (
        RemovedComponents<ChildOf>,
        RemovedComponents<Children>,
    ),
    // by the clipping
    (clip_contexts, mut removed_overrides, mut removed_fixed): (
        Query<(), Or<(Added<OverrideClip>, Added<FixedNode>)>>,
        RemovedComponents<OverrideClip>,
        RemovedComponents<FixedNode>,
    ),
) {
    // The readers are read to the end, so that a removal counts in one frame only. A node
    // despawned is a `Node` removed, and a node despawned or parked a `ComputedStackIndex`;
    // `ChildOf` and `Children` removed count on a node that stays (a new root, a node left
    // without children).
    let moved = removed_parents
        .read()
        .chain(removed_children.read())
        .filter(|e| ui_nodes.contains(*e))
        .count()
        > 0;
    // what the nodes found changed, each thing read by both, by the layout, by the stack
    let (mut tree, mut layout, mut stack) = (moved, false, false);
    let mut transforms: Vec<(Entity, UiTransform)> = Vec::new();
    for entity in &touched {
        tree = tree || trees.contains(entity) || parents.contains(entity);
        // a text or an image measured again the same changes nothing the layout computes
        layout = layout
            || laid_out.contains(entity)
            || (measured.contains(entity) && !sizes.same.contains(&entity));
        stack = stack || stacked.contains(entity);
        if let Ok((entity, transform)) = transformed.get(entity) {
            transforms.push((entity, *transform));
        }
    }
    let mut removed_node = false;
    for entity in removed_nodes.read() {
        removed_node = true;
        placed.0.remove(&entity);
        sizes.fixed.remove(&entity);
        sizes.images.remove(&entity);
    }
    let removed_stacked =
        removed_stacked.read().count() + removed_z.read().count() + removed_global_z.read().count()
            > 0;
    changes.layout = tree || removed_node || layout || !styled.is_empty();
    changes.stack = tree || removed_stacked || stack || !global.is_empty();
    let clip_contexts = removed_overrides.read().count() + removed_fixed.read().count() > 0
        || !clip_contexts.is_empty();
    changes.clip = changes.layout || clip_contexts || !transforms.is_empty();
    if !transforms.is_empty() {
        // the layout composes the moves of the frames it runs in; the others are composed here,
        // if each node moved was placed before
        changes.layout = changes.layout || !move_by_transforms(&transforms, &placed, &mut movable);
        for (entity, transform) in transforms {
            placed.0.insert(entity, transform);
        }
    }
}

/// Composes the `UiGlobalTransform` of each node `moved` by its `UiTransform`, and those of its
/// descendants, as `ui_layout_system` would: it places a node at `parent * local_centre *
/// transform`, and its descendants from it. The transform the node was placed with is taken off
/// on the right and the new one put on, and the change of the node is put on its descendants on
/// the left. Returns false, writing nothing, if a node moved was never placed or is not laid out
/// (parked), for the layout to place it.
fn move_by_transforms(
    moved: &[(Entity, UiTransform)],
    placed: &Placed,
    (nodes, globals, children): &mut Movable,
) -> bool {
    // as the layout resolves a transform: in physical px, against the node's size and the target's,
    // with the font sizes the layout gave the node
    let affine =
        |transform: &UiTransform, node: &ComputedNode, target: &ComputedUiRenderTargetInfo| {
            transform.compute_affine(
                node.inverse_scale_factor.recip(),
                node.size,
                target.physical_size().as_vec2(),
                node.em_size,
                node.rem_size,
            )
        };
    let mut moves: Vec<(Entity, Affine2, Affine2)> = Vec::new();
    for &(entity, ref transform) in moved {
        let (Some(before), Ok((Some(node), target))) = (placed.0.get(&entity), nodes.get(entity))
        else {
            return false;
        };
        let undone = affine(before, node, target);
        if undone.matrix2.determinant() == 0.0 {
            return false;
        }
        moves.push((entity, undone.inverse(), affine(transform, node, target)));
    }
    // (the moves of a node and of one of its descendants compose in any order: one is put on
    // the right of the descendant's transform, the other on its left)
    for (entity, undo, redo) in moves {
        let Ok(mut global) = globals.get_mut(entity) else {
            continue;
        };
        let was = global.affine();
        let now = was * undo * redo;
        *global = now.into();
        let change = now * was.inverse();
        let mut below: Vec<Entity> = children
            .get(entity)
            .map_or_else(|_| Vec::new(), |c| c.iter().collect());
        while let Some(child) = below.pop() {
            let Ok(mut global) = globals.get_mut(child) else {
                continue;
            };
            *global = (change * global.affine()).into();
            if let Ok(grandchildren) = children.get(child) {
                below.extend(grandchildren.iter());
            }
        }
    }
    true
}
