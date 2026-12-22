//! The slots of the catalog's grid: only those of the rows in view.
//!
//! The catalog has some 900 items, whose slots would be some 2700 UI nodes, laid out, clipped,
//! stacked, picked and drawn in every frame, of which the screen shows a tenth. The items it
//! shows are a list (`CatalogShown`), and `keep_catalog_slots` makes the slots of the rows around
//! the view, each at the place of its item in the grid. The last row always has its slots: the
//! grid is as high as if every row had them, for the wheel and the scrollbar.

use std::collections::{BTreeSet, HashMap};

use bevy::{
    input_focus::{FocusCause, InputFocus},
    prelude::*,
};
use shared::world::ItemId;

use super::display::browser_shown;
use super::layout::BrowserLayout;
use super::setup::spawn_catalog_slot;
use super::{BookmarkSlot, CatalogGrid, CatalogSlot, ItemBrowserState, RecentSlot};
use crate::ui::hud::{HudBottom, InventoryRoot};
use crate::ui::theme;
use crate::ui::widgets::list::ring_room;
use crate::ui::widgets::slot::{slot_node, SlotIcon, SLOT_SIZE};
use crate::world::{MaterialResource, TexturesRebuilt};

/// The rows made above the view and below it: the arrows and Tab move the focus to a slot that
/// is there, one row at a time, and what scrolls the list after the slots are made in a frame (a
/// finger) shows rows already there.
const MARGIN_ROWS: usize = 2;

/// What the catalog shows, whether its slots are made or not (`filter_catalog`).
#[derive(Resource, Default)]
pub struct CatalogShown {
    /// The items kept by the search, the category, the pack and Craftable, in the order of the
    /// grid.
    pub items: Vec<ItemId>,
    /// The item of `items` whose slot in the grid takes the focus in this frame, made and
    /// scrolled into view if it is not.
    pub refocus: Option<ItemId>,
}

/// The slots of the grid, without those of the bookmarks and of the recent crafts.
pub type InGrid = (
    With<CatalogSlot>,
    Without<BookmarkSlot>,
    Without<RecentSlot>,
);

/// From the top of a row to the top of the next one.
fn row_step() -> f32 {
    SLOT_SIZE + theme::space_xs()
}

/// How far down a list `height` high can scroll over `rows` rows.
fn scroll_end(rows: usize, height: f32) -> f32 {
    let content = 2.0 * ring_room() + rows as f32 * row_step() - theme::space_xs();
    (content - height).max(0.0)
}

/// Where a list `height` high scrolled to `top` scrolls to bring the row `row` into view: as
/// little as it can, as Bevy's `ScrollIntoView`, which needs a slot already laid out.
fn scroll_to_row(row: usize, top: f32, height: f32) -> f32 {
    let row_top = ring_room() + row as f32 * row_step();
    if row_top < top {
        row_top
    } else {
        top.max(row_top + SLOT_SIZE - height)
    }
}

/// The rows whose slots are made, out of `rows`, in a list `height` high scrolled to `top`: those
/// in view and `MARGIN_ROWS` more on each side, those around the focused one, which the arrows
/// move from once scrolled away, and the first and the last, where Tab enters the catalog and
/// which give the grid its height.
fn rows_made(rows: usize, top: f32, height: f32, focused: Option<usize>) -> BTreeSet<usize> {
    let row_at = |y: f32| ((y - ring_room()).max(0.0) / row_step()) as usize;
    let in_view = row_at(top).saturating_sub(MARGIN_ROWS)..=row_at(top + height) + MARGIN_ROWS;
    let around = focused.map(|row| row.saturating_sub(1)..=row + 1);
    in_view
        .chain(around.into_iter().flatten())
        .chain([0, rows.saturating_sub(1)])
        .filter(|&row| row < rows)
        .collect()
}

/// What `keep_catalog_slots` remembers of the frames before.
#[derive(Default)]
pub struct Kept {
    /// Whether the catalog showed in the last frame: its list was laid out.
    laid_out: bool,
    /// The height of the list when it was last laid out, after that of the window it was in.
    heights: (f32, f32),
    /// What had the focus.
    focus: Option<Entity>,
}

/// Gives the grid the slots of the rows in view (`rows_made`) of the items of `CatalogShown`
/// while the browser shows, in their order, and none while it is hidden: Bevy lays them out even
/// so. The slot of an item stays the same entity while its row is made.
///
/// The list scrolls to the slot that takes the focus here rather than with `ScrollIntoView`, so
/// that the rows around it are made in the same frame.
///
/// The slots of the items only the content files define take their icons again, whose textures
/// may have been loaded since (`TexturesRebuilt`).
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn keep_catalog_slots(
    mut commands: Commands,
    materials: Res<MaterialResource>,
    layout: Res<BrowserLayout>,
    state: Res<ItemBrowserState>,
    inventory_root: Query<&Visibility, With<InventoryRoot>>,
    bottom: Single<&ComputedNode, With<HudBottom>>,
    mut rebuilt: MessageReader<TexturesRebuilt>,
    mut catalog: ResMut<CatalogShown>,
    mut focus: ResMut<InputFocus>,
    mut kept: Local<Kept>,
    grid: Single<(Entity, &ChildOf, Option<&Children>), With<CatalogGrid>>,
    mut lists: Query<(&ComputedNode, &mut ScrollPosition)>,
    mut slots: Query<(Entity, &CatalogSlot, &Children, &mut Node), InGrid>,
    mut icons: Query<&mut ImageNode, With<SlotIcon>>,
) {
    let textures = rebuilt.read().count() > 0;
    let refocus = catalog.refocus;
    if refocus.is_some() {
        catalog.refocus = None;
    }
    let laid_out = std::mem::take(&mut kept.laid_out);
    let open = matches!(inventory_root.single(), Ok(&Visibility::Visible));
    if !browser_shown(open, &layout, &state) {
        for (slot, ..) in &slots {
            commands.entity(slot).despawn();
        }
        if refocus.is_some() {
            focus.clear();
        }
        return;
    }
    let Some(atlas) = materials.items.as_ref() else {
        return;
    };
    if textures {
        for (_, slot, children, _) in &slots {
            if slot.0.index() < ItemId::ENGINE.len() {
                continue;
            }
            for child in children.iter() {
                if let Ok(mut icon) = icons.get_mut(child) {
                    icon.texture_atlas = atlas.sprite(&format!("{:?}", slot.0));
                }
            }
        }
    }
    // The recipes hide the catalog, which stays as it is until they are left
    if state.view.is_some() {
        return;
    }
    let (grid, list, children) = *grid;
    let Ok((node, mut scroll)) = lists.get_mut(list.parent()) else {
        return;
    };

    // The height of a list not laid out yet, as the browser opens, is the one it had, or at most
    // that of the window
    let window = bottom.size().y * bottom.inverse_scale_factor();
    let height = node.size().y * node.inverse_scale_factor();
    if laid_out && height > 0.0 {
        kept.heights = (window, height);
    }
    kept.laid_out = true;
    let height = if kept.heights.0 == window {
        kept.heights.1
    } else {
        window
    };

    let items = &catalog.items;
    let columns = layout.columns.max(1) as usize;
    let rows = items.len().div_ceil(columns);
    let index_of = |item: ItemId| items.iter().position(|&shown| shown == item);
    let refocus = refocus.and_then(index_of);
    let focused = match focus.get().and_then(|focused| slots.get(focused).ok()) {
        _ if refocus.is_some() => refocus,
        Some((_, slot, ..)) => {
            let index = index_of(slot.0);
            // The catalog no longer shows it: its slot goes
            if index.is_none() {
                focus.clear();
            }
            index
        }
        None => None,
    }
    .map(|index| index / columns);
    let mut top = scroll.y.clamp(0.0, scroll_end(rows, height));
    if let Some(row) = focused.filter(|_| refocus.is_some() || focus.get() != kept.focus) {
        let to = scroll_to_row(row, top, height);
        if to != top {
            top = to;
            scroll.y = to;
        }
    }

    let mut made: HashMap<ItemId, Entity> = slots
        .iter()
        .map(|(entity, slot, ..)| (slot.0, entity))
        .collect();
    let mut in_order = Vec::new();
    for row in rows_made(rows, top, height, focused) {
        let first = row * columns;
        for (column, &item) in items[first..].iter().take(columns).enumerate() {
            let place = (
                GridPlacement::start(row as i16 + 1),
                GridPlacement::start(column as i16 + 1),
            );
            let slot = match made.remove(&item) {
                Some(slot) => {
                    if let Ok((.., mut node)) = slots.get_mut(slot) {
                        if (node.grid_row, node.grid_column) != place {
                            (node.grid_row, node.grid_column) = place;
                        }
                    }
                    slot
                }
                None => {
                    let slot = spawn_catalog_slot(&mut commands, grid, item, atlas);
                    commands.entity(slot).insert(Node {
                        grid_row: place.0,
                        grid_column: place.1,
                        ..slot_node()
                    });
                    slot
                }
            };
            if refocus == Some(first + column) {
                focus.set(slot, FocusCause::Navigated);
            }
            in_order.push(slot);
        }
    }
    kept.focus = focus.get();
    for slot in made.into_values() {
        commands.entity(slot).despawn();
    }
    // Tab goes through the slots in the order of the children
    if !children
        .into_iter()
        .flat_map(|children| children.iter())
        .eq(in_order.iter().copied())
    {
        commands.entity(grid).replace_children(&in_order);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEIGHTS: [f32; 4] = [90.0, 270.0, 433.5, 1200.0];

    /// The bug: a hole in the catalog, a row in view without its slots, wherever the list is
    /// scrolled to, or a row the arrows reach next that is not there.
    #[test]
    fn every_row_in_view_and_the_next_one_on_each_side_are_made() {
        for height in HEIGHTS {
            for rows in [1, 2, 7, 113] {
                let end = scroll_end(rows, height);
                let mut top = 0.0;
                while top <= end {
                    let made = rows_made(rows, top, height, None);
                    assert!(made.contains(&0) && made.contains(&(rows - 1)));
                    for row in 0..rows {
                        let row_top = ring_room() + row as f32 * row_step();
                        let near = row_top + SLOT_SIZE + row_step() > top
                            && row_top - row_step() < top + height;
                        assert!(
                            !near || made.contains(&row),
                            "row {row} of {rows} missing at {top} in {height}"
                        );
                    }
                    top += 7.0;
                }
            }
            assert!(rows_made(0, 0.0, height, None).is_empty());
        }
    }

    /// The bug: the slots of the whole catalog made again, as many as it has rows.
    #[test]
    fn the_rows_made_do_not_grow_with_the_catalog() {
        for height in HEIGHTS {
            let made = |rows| rows_made(rows, 3000.0, height, Some(5)).len();
            assert_eq!(made(200), made(20_000));
        }
    }

    /// The bug: a focus moved out of view, or one already in view that scrolls the list.
    #[test]
    fn the_list_scrolls_to_a_focused_row_only_when_it_is_out_of_view() {
        let rows = 113;
        for height in HEIGHTS {
            for top in [0.0, 500.0, scroll_end(rows, height)] {
                for row in 0..rows {
                    let to = scroll_to_row(row, top, height);
                    let row_top = ring_room() + row as f32 * row_step();
                    let seen = |top: f32| row_top >= top && row_top + SLOT_SIZE <= top + height;
                    assert!(seen(to), "row {row} from {top} in {height}: {to}");
                    assert!(!seen(top) || to == top, "row {row} moved {top} to {to}");
                    assert!((0.0..=scroll_end(rows, height)).contains(&to));
                }
            }
        }
    }

    /// The bug: the focus left on a slot scrolled away, from which the arrows go nowhere.
    #[test]
    fn the_rows_around_a_focus_scrolled_away_stay_made() {
        let made = rows_made(113, 4000.0, 400.0, Some(20));
        assert!([19, 20, 21].iter().all(|row| made.contains(row)));
        assert!(!made.contains(&30));
    }
}
