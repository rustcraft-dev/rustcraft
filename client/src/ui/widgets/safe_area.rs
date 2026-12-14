//! The part of the screen a notch or a camera hole leaves: the game fills the whole screen, and
//! only what is pressed or read keeps clear of them (`KeepClear`). Nothing to keep clear of on a
//! computer, whose insets are 0.

use bevy::prelude::*;

/// How far from each edge of the window the notch reaches, in physical pixels.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct SafeArea {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl SafeArea {
    /// The insets in logical pixels of the UI, for a window of `scale_factor`.
    pub fn logical(self, scale_factor: f32) -> UiRect {
        let logical = |inset: f32| px(inset / scale_factor.max(0.01));
        UiRect {
            left: logical(self.left),
            right: logical(self.right),
            top: logical(self.top),
            bottom: logical(self.bottom),
        }
    }
}

/// On a node at the edges of the window.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeepClear {
    /// It fills the window: what it holds stays clear of the notch, its ground goes on under it.
    Content,
    /// It is anchored to an edge, which it stands further from.
    Anchored,
    /// It fills a node whose `Content` is clear of the notch, and goes on under it.
    Beneath,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<SafeArea>()
        .add_systems(PostUpdate, keep_clear.before(bevy::ui::UiSystems::Layout));
    #[cfg(target_os = "android")]
    app.add_systems(Update, read_safe_area);
    #[cfg(target_os = "ios")]
    app.add_systems(Update, read_safe_area_of_ios);
}

/// Moves the nodes clear of the notch, as they are spawned and as the phone turns over.
fn keep_clear(
    area: Res<SafeArea>,
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    mut nodes: Query<(Ref<KeepClear>, &mut Node)>,
    mut last: Local<UiRect>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let insets = area.logical(window.scale_factor() * ui_scale.0);
    let moved = *last != insets;
    *last = insets;
    for (keeps, mut node) in &mut nodes {
        if !moved && !keeps.is_added() {
            continue;
        }
        match *keeps {
            KeepClear::Content => node.border = insets,
            KeepClear::Anchored => node.margin = insets,
            KeepClear::Beneath => {
                let UiRect {
                    left,
                    right,
                    top,
                    bottom,
                } = insets;
                (node.left, node.right, node.top, node.bottom) = (-left, -right, -top, -bottom);
                (node.width, node.height) = (Val::Auto, Val::Auto);
            }
        }
    }
}

/// Asks Android for the notch twice a second: it changes side when the phone turns over.
#[cfg(target_os = "android")]
fn read_safe_area(
    time: Res<Time<Real>>,
    mut next: Local<f32>,
    mut area: ResMut<SafeArea>,
    _main_thread: bevy::ecs::system::NonSendMarker,
) {
    *next -= time.delta_secs();
    if *next > 0.0 {
        return;
    }
    *next = 0.5;
    let ask = |method| crate::platform::activity::ask(method) as f32;
    area.set_if_neq(SafeArea {
        left: ask("insetLeft"),
        top: ask("insetTop"),
        right: ask("insetRight"),
        bottom: ask("insetBottom"),
    });
}

/// Reads the notch and the home bar of an iPhone twice a second, from winit: on iOS the window's
/// inner rectangle is its safe area, the outer one the whole screen.
#[cfg(target_os = "ios")]
fn read_safe_area_of_ios(
    time: Res<Time<Real>>,
    mut next: Local<f32>,
    mut area: ResMut<SafeArea>,
    window: Query<Entity, With<bevy::window::PrimaryWindow>>,
    _main_thread: bevy::ecs::system::NonSendMarker,
) {
    *next -= time.delta_secs();
    if *next > 0.0 {
        return;
    }
    *next = 0.5;
    let Ok(entity) = window.single() else {
        return;
    };
    let read = bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        let window = windows.get_window(entity)?;
        let inner = window.inner_position().ok()?;
        let outer = window.outer_position().ok()?;
        let (inner_size, outer_size) = (window.inner_size(), window.outer_size());
        let left = (inner.x - outer.x).max(0) as f32;
        let top = (inner.y - outer.y).max(0) as f32;
        let right = (outer_size.width as f32 - inner_size.width as f32 - left).max(0.0);
        let bottom = (outer_size.height as f32 - inner_size.height as f32 - top).max(0.0);
        Some(SafeArea {
            left,
            top,
            right,
            bottom,
        })
    });
    if let Some(read) = read {
        area.set_if_neq(read);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_node_comes_back_to_the_edge_when_the_notch_goes_to_the_other_side() {
        let mut app = App::new();
        app.insert_resource(SafeArea {
            left: 80.0,
            ..default()
        })
        .insert_resource(UiScale(2.0))
        .add_systems(Update, keep_clear);
        app.world_mut()
            .spawn((Window::default(), bevy::window::PrimaryWindow));
        let edge = app
            .world_mut()
            .spawn((Node::default(), KeepClear::Anchored))
            .id();
        app.update();
        let margin = |app: &App| app.world().get::<Node>(edge).unwrap().margin;
        assert_eq!(margin(&app).left, px(40.0), "in pixels of the UI");
        app.insert_resource(SafeArea {
            right: 80.0,
            ..default()
        });
        app.update();
        assert_eq!(margin(&app).left, px(0.0));
        assert_eq!(margin(&app).right, px(40.0));
    }
}
