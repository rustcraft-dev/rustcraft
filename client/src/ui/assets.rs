use bevy::prelude::*;

// The fonts of Braise, the look of every product of Rustcraft: Pixelify Sans for the titles, the
// tabs, the buttons and the figures of the HUD, Rubik for the text. Fira Mono for what needs a
// fixed width (F3, the characters the two others lack).
pub const FONT_PATH: &str = "fonts/PixelifySans-Medium.ttf";
pub const TEXT_FONT_PATH: &str = "fonts/Rubik-Regular.ttf";
/// Rubik of weight 500: the names and the labels.
pub const TEXT_MEDIUM_FONT_PATH: &str = "fonts/Rubik-Medium.ttf";
pub const MONO_FONT_PATH: &str = "fonts/FiraMono-Medium.ttf";

// Path to icons
pub const TITLE_IMAGE_PATH: &str = "./graphics/title.png";

/// The display font, Pixelify Sans: titles, tabs, buttons, the figures of the HUD.
pub fn load_font(asset_server: &Res<AssetServer>) -> Handle<Font> {
    asset_server.load(FONT_PATH)
}

pub fn load_title_image(asset_server: &Res<AssetServer>) -> Handle<Image> {
    asset_server.load(TITLE_IMAGE_PATH)
}
