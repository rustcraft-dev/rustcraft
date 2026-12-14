//! The pictures and fonts of the launcher, in its binary: it runs with nothing beside it.

pub const ICON: &[u8] = include_bytes!("../../assets/icon.png");
pub const TITLE: &[u8] = include_bytes!("../../assets/title.png");
/// RustCraft Regular, the game's pixel font, and RustCraft Accents, the letters it lacks (the
/// game's files, `docs/ASSETS.md`).
pub const DISPLAY_FONT: &[u8] = include_bytes!("../../assets/fonts/RustCraftRegular.otf");
pub const ACCENTS_FONT: &[u8] = include_bytes!("../../assets/fonts/RustCraftAccents.ttf");
/// Rubik, the text (SIL Open Font License, `assets/fonts/Rubik-OFL.txt`), cut to the Latin letters
/// and punctuation.
pub const BODY_FONT: &[u8] = include_bytes!("../../assets/fonts/Rubik-Regular.ttf");
pub const MEDIUM_FONT: &[u8] = include_bytes!("../../assets/fonts/Rubik-Medium.ttf");

/// The pictures of the game, behind the Play tab and on the cards of the news.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    Terrain,
    Village,
    Space,
    Multiplayer,
    Abyss,
}

impl Picture {
    pub const ALL: [Picture; 5] = [
        Picture::Terrain,
        Picture::Village,
        Picture::Space,
        Picture::Multiplayer,
        Picture::Abyss,
    ];

    pub fn bytes(self) -> (&'static str, &'static [u8]) {
        match self {
            Picture::Terrain => (
                "bytes://terrain.jpg",
                include_bytes!("../../assets/terrain.jpg"),
            ),
            Picture::Village => (
                "bytes://village.jpg",
                include_bytes!("../../assets/village.jpg"),
            ),
            Picture::Space => (
                "bytes://space.jpg",
                include_bytes!("../../assets/space.jpg"),
            ),
            Picture::Multiplayer => (
                "bytes://multiplayer.jpg",
                include_bytes!("../../assets/multiplayer.jpg"),
            ),
            Picture::Abyss => (
                "bytes://abyss.jpg",
                include_bytes!("../../assets/abyss.jpg"),
            ),
        }
    }
}

/// Width over height of every picture.
const ASPECT: f32 = 16.0 / 9.0;

/// Draws `picture` over `rect`, cropped to fill it, `zoom` times closer (1 or more, towards the
/// middle) and at `opacity`.
pub fn cover_with(ui: &egui::Ui, picture: Picture, rect: egui::Rect, zoom: f32, opacity: f32) {
    use egui::{Pos2, Rect};
    let wanted = rect.width() / rect.height().max(1.0);
    let uv = if wanted > ASPECT {
        let h = ASPECT / wanted;
        Rect::from_min_max(
            Pos2::new(0.0, (1.0 - h) / 2.0),
            Pos2::new(1.0, (1.0 + h) / 2.0),
        )
    } else {
        let w = wanted / ASPECT;
        Rect::from_min_max(
            Pos2::new((1.0 - w) / 2.0, 0.0),
            Pos2::new((1.0 + w) / 2.0, 1.0),
        )
    };
    let zoom = zoom.max(1.0);
    let uv = Rect::from_center_size(uv.center(), uv.size() / zoom);
    let (uri, bytes) = picture.bytes();
    egui::Image::from_bytes(uri, bytes)
        .uv(uv)
        .tint(egui::Color32::WHITE.gamma_multiply(opacity.clamp(0.0, 1.0)))
        .paint_at(ui, rect);
}
