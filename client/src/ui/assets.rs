use bevy::prelude::*;

// The fonts of the game: RustCraft Regular, its pixel font, for everything, the titles as the
// text (the site and the launcher read their text in Rubik, the game stays pixel). Fira Mono for what needs a fixed width
// (F3, the characters the pixel font and its accents lack).
pub const FONT_PATH: &str = "fonts/RustCraftRegular-Bmg3.otf";
/// The font of the text: the display font too, the game is pixel all through.
pub const TEXT_FONT_PATH: &str = FONT_PATH;
/// The font of the names and the labels: the display font too.
pub const TEXT_MEDIUM_FONT_PATH: &str = FONT_PATH;
pub const MONO_FONT_PATH: &str = "fonts/FiraMono-Medium.ttf";

// Path to icons
pub const TITLE_IMAGE_PATH: &str = "./graphics/title.png";

/// The display font, RustCraft Regular: titles, tabs, buttons, the figures of the HUD.
pub fn load_font(asset_server: &Res<AssetServer>) -> Handle<Font> {
    asset_server.load(FONT_PATH)
}

pub fn load_title_image(asset_server: &Res<AssetServer>) -> Handle<Image> {
    asset_server.load(TITLE_IMAGE_PATH)
}
