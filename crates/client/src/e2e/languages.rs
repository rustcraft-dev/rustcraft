//! Every language of the files lays out the main screens: the home, each tab of the settings,
//! the pause menu and the inventory, with nothing out of the window or overlapping. A language
//! without its texts yet shows the English ones and passes; a translation too long for a button
//! does not.

use accesskit::Role;
use bevy::prelude::*;

use super::game::enter_world;
use super::harness::{Harness, SCREEN, STARTUP};
use super::helpers::main_menu;
use super::locator::Locator as L;
use super::seed::GameFolder;
use crate::i18n::{in_language, Language};
use crate::ui::hud::InventoryRoot;
use crate::ui::menus::pause::PAUSE_TITLE;
use crate::ui::menus::settings::SettingsTab;
use crate::ui::rebuild::RebuildScreens;

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn every_language_lays_out_the_home_and_every_tab_of_the_settings() {
    let mut h = main_menu();
    h.resize(800, 600);
    h.wait_for_ui_images();
    for language in Language::all() {
        in_language(language, || {
            // the home is built again in the language, then the settings
            h.world_mut().write_message(RebuildScreens);
            // the menu is entered again over a few frames
            h.frames(10);
            let settings = L::role_lang(Role::Button, "home.settings");
            h.wait_for(&settings, STARTUP);
            h.click(&settings);
            for tab in SettingsTab::ALL {
                let tab = L::role(Role::Tab, tab.label());
                h.wait_for(&tab, SCREEN);
                h.click(&tab);
                h.frames(3);
                h.assert_layout_sane();
            }
            h.click(&L::role_lang(Role::Button, "common.back"));
            h.wait_for(&L::role_lang(Role::Button, "home.singleplayer"), SCREEN);
            h.frames(3);
            h.assert_layout_sane();
        });
    }
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn every_language_lays_out_the_pause_menu_and_the_inventory() {
    let mut h = enter_world(GameFolder::new().with_world("Languages"), "Languages");
    h.resize(800, 600);
    let h = &mut h;
    for language in Language::all() {
        in_language(language, || {
            h.press(KeyCode::Escape);
            h.wait_for(&L::role_lang(Role::Dialog, PAUSE_TITLE), SCREEN);
            h.frames(3);
            h.assert_layout_sane();
            h.press(KeyCode::Escape);
            wait_gone(h, &L::role_lang(Role::Dialog, PAUSE_TITLE));

            h.press(KeyCode::KeyE);
            h.wait_for(&L::marker::<InventoryRoot>(), SCREEN);
            h.frames(3);
            h.assert_layout_sane();
            h.press(KeyCode::Escape);
            wait_gone(h, &L::marker::<InventoryRoot>());
        });
    }
}

/// Runs frames until `locator` shows no more, a closed screen.
#[track_caller]
fn wait_gone(h: &mut Harness, locator: &L) {
    for _ in 0..600 {
        if !h.is_visible(locator) {
            return;
        }
        h.frames(1);
    }
    panic!("{locator:?} still shows");
}
