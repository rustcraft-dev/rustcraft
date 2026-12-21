//! The sizes of the saved worlds on their cards. A world has thousands of files, whose sizes the
//! disk takes hundreds of milliseconds to give the first time: they are measured beside the
//! frames, and shown once known.

use std::collections::HashMap;
use std::path::PathBuf;

use bevy::prelude::*;
use bevy::tasks::{block_on, futures_lite::future};

use super::super::worlds::{folder_size, format_size, WorldSummary};
use super::super::MenuState;
use super::{CloudOnly, WorldCard};
use crate::frame_work::{spawn_first, Work};
use crate::i18n::trf;

/// The sizes of the worlds of this device.
#[derive(Resource, Default)]
pub(super) struct WorldSizes {
    /// The last ones measured, by the name of the world: shown while they are measured again.
    known: HashMap<String, u64>,
    measuring: Option<Work<HashMap<String, u64>>>,
}

/// A text that shows the size of this world, once it is measured.
#[derive(Component)]
pub(super) struct SizeText {
    pub world: String,
    /// `612 MB on disk`, rather than the size alone.
    pub on_disk: bool,
}

/// The size of a world as a text shows it, empty until it is measured.
pub(super) fn size_label(size: Option<u64>, on_disk: bool) -> String {
    match size.map(format_size) {
        Some(size) if on_disk => trf("worlds.on_disk", &[("size", &size)]),
        Some(size) => size,
        None => String::new(),
    }
}

impl WorldSizes {
    /// Gives `worlds`, of the folder `saves`, the sizes last measured, and measures them again.
    pub fn measure(&mut self, saves: PathBuf, worlds: &mut [WorldSummary]) {
        for world in worlds.iter_mut() {
            world.size = self.known.get(&world.name).copied();
        }
        let names: Vec<String> = worlds.iter().map(|world| world.name.clone()).collect();
        self.measuring = Some(spawn_first(async move {
            names
                .into_iter()
                .map(|name| {
                    let size = folder_size(&saves.join(&name));
                    (name, size)
                })
                .collect()
        }));
    }
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<WorldSizes>().add_systems(
        Update,
        show_measured_sizes.run_if(in_state(MenuState::Solo)),
    );
}

/// Shows the sizes on the cards and in the detail pane as soon as they are measured.
fn show_measured_sizes(
    mut sizes: ResMut<WorldSizes>,
    mut cards: Query<&mut WorldCard, Without<CloudOnly>>,
    mut texts: Query<(&SizeText, &mut Text)>,
) {
    let measured = sizes
        .measuring
        .as_mut()
        .and_then(|task| block_on(future::poll_once(task)));
    let Some(measured) = measured else {
        return;
    };
    for mut card in &mut cards {
        card.0.size = measured.get(&card.0.name).copied();
    }
    for (shown, mut text) in &mut texts {
        let label = size_label(measured.get(&shown.world).copied(), shown.on_disk);
        if text.0 != label {
            text.0 = label;
        }
    }
    sizes.known = measured;
    sizes.measuring = None;
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;

    use super::*;
    use crate::ui::menus::worlds::list_worlds;

    /// Without the text and the card brought up to date, a world would show no size, and deleting
    /// it would not say how much is lost.
    #[test]
    fn a_world_shows_its_size_once_measured_and_keeps_it_when_listed_again() {
        let saves = tempfile::tempdir().unwrap();
        let world = saves.path().join("Home");
        std::fs::create_dir_all(world.join("chunks")).unwrap();
        std::fs::write(world.join(shared::world::meta::WORLD_FILE), "").unwrap();
        std::fs::write(world.join("chunks/a.region"), vec![0u8; 5000]).unwrap();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_state(MenuState::Solo);
        plugin(&mut app);

        let mut listed = list_worlds(saves.path());
        let mut sizes = app.world_mut().resource_mut::<WorldSizes>();
        sizes.measure(saves.path().to_path_buf(), &mut listed);
        assert_eq!(listed[0].size, None);
        let card = app.world_mut().spawn(WorldCard(listed[0].clone())).id();
        let shown = SizeText {
            world: "Home".to_string(),
            on_disk: false,
        };
        let text = app.world_mut().spawn((shown, Text::default())).id();
        while app.world().resource::<WorldSizes>().measuring.is_some() {
            app.update();
            std::thread::yield_now();
        }
        let size = Some(folder_size(&world));
        assert_eq!(app.world().get::<WorldCard>(card).unwrap().0.size, size);
        let text = app.world().get::<Text>(text).unwrap();
        assert_eq!(text.0, size_label(size, false));

        let mut listed = list_worlds(saves.path());
        let mut sizes = app.world_mut().resource_mut::<WorldSizes>();
        sizes.measure(saves.path().to_path_buf(), &mut listed);
        assert_eq!(listed[0].size, size);
    }
}
