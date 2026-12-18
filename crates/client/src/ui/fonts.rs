//! The fonts of the UI, kept loaded, and what each one draws.
//!
//! The game draws its whole UI in rustcraft regular (`FONT_PATH`), its pixel font, the titles as
//! the text, as the launcher and the sites do. rustcraft accents
//! (`assets/fonts/rustcraft-accents.ttf`, drawn by `tools/assetgen/generate_accent_font.py`), the
//! letters the pixel font lacks (the accented Latin letters, Vietnamese included, and the Cyrillic of
//! Russian and Ukrainian), is given to the text engine as the fallback of every Latin and Cyrillic
//! text, glyph by glyph: it also draws the narrow no-break space and the crown. rustcraft cjk
//! (`assets/fonts/rustcraft-cjk.ttf`, the characters of our texts cut out of Fusion Pixel Font by
//! `tools/assetgen/generate_cjk_font.py`) is that of the Han, kana and Hangul texts, and of the
//! CJK punctuation after the accents: a pixel of its glyphs is a pixel of ours.

use bevy::asset::uuid_handle;
use bevy::prelude::*;
use bevy::text::FontCx;
use fontique::Script;

pub const ACCENTS_FONT_PATH: &str = "fonts/rustcraft-accents.ttf";
pub const CJK_FONT_PATH: &str = "fonts/rustcraft-cjk.ttf";

/// The fonts the text engine falls back on, glyph by glyph: their file, their family, and the
/// scripts whose texts take them, in order after the font of the text. `Zyyy` is the script of
/// the punctuation and the spaces, which is that of no language, `Zinh` that of the combining marks.
const FALLBACKS: [(&str, &str, &[[u8; 4]]); 2] = [
    (
        ACCENTS_FONT_PATH,
        "rustcraft accents",
        &[*b"Latn", *b"Cyrl", *b"Zyyy", *b"Zinh"],
    ),
    (
        CJK_FONT_PATH,
        "rustcraft cjk",
        &[*b"Hani", *b"Hira", *b"Kana", *b"Hang", *b"Zyyy"],
    ),
];

/// Every character rustcraft regular (`FONT_PATH`) draws, read from its character map: the tests
/// check the texts against it, the chat falls back by the text font's.
#[cfg(test)]
pub const DISPLAY_FONT_CHARS: &str = TEXT_FONT_CHARS;

/// Every character the text font (`TEXT_FONT_PATH`, rustcraft regular as the display font) draws,
/// read from its character map.
pub const TEXT_FONT_CHARS: &str = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_abcdefghijklmnopqrstuvwxyz{|}~¡¢£¤§«¬\u{ad}®±¶·¸»¿ÄÅÆÇÑØÜàáâåæçêëíîñòóôö÷øùúûüÿƒΩ—•∑√∞≈⌂☺☻☼♀♂♠♣♥♦";

/// The characters of rustcraft accents.
pub const ACCENTS_FONT_CHARS: &str = "`\u{a0}ª°²³¹ºÀÁÂÃÈÉÊËÌÍÎÏÐÒÓÔÕÖ×ÙÚÛÝÞßãäèéìïðõýþĀāĂăĄąĆćĈĉĊċČčĎďĐđĒēĔĕĖėĘęĚěĜĝĞğĠġĢģĤĥĦħĨĩĪīĬĭĮįİıĲĳĴĵĶķĸĹĺĻļĽľĿŀŁłŃńŅņŇňŉŊŋŌōŎŏŐőŒœŔŕŖŗŘřŚśŜŝŞşŠšŢţŤťŦŧŨũŪūŬŭŮůŰűŲųŴŵŶŷŸŹźŻżŽžſƠơƯưȘșȚțЁЄЅІЇЈЎАБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдежзийклмнопрстуфхцчшщъыьэюяёєѕіїјўҐґẞẠạẢảẤấẦầẨẩẪẫẬậẮắẰằẲẳẴẵẶặẸẹẺẻẼẽẾếỀềỂểỄễỆệỈỉỊịỌọỎỏỐốỒồỔổỖỗỘộỚớỜờỞởỠỡỢợỤụỦủỨứỪừỬửỮữỰựỲỳỴỵỶỷỸỹ‐‑–‘’‚“”„…\u{202f}‹›№−♛";

/// The fonts of `FALLBACKS`, kept loaded, and whether the text engine falls back on each yet.
#[derive(Resource)]
struct FallbackFonts {
    _handles: Vec<Handle<Font>>,
    registered: [bool; FALLBACKS.len()],
}

impl FallbackFonts {
    fn all_registered(&self) -> bool {
        self.registered.iter().all(|&done| done)
    }
}

/// The fonts of the UI, kept loaded for the whole game. A font whose last handle
/// goes, as the mono font's when the player leaves a world, is taken out of the text engine,
/// which then rebuilds its collection without the fallback on the accents; loaded again, it is a
/// font of a new id, whose glyphs are drawn again into new atlases at the next entry into a
/// world, a transfer between servers included, while the old atlases are never freed.
#[derive(Resource)]
struct KeptFonts {
    _handles: [Handle<Font>; 4],
}

/// The text font, rustcraft regular, built into the game: a widget takes it with no
/// `AssetServer`, and it is there from the first frame.
pub const TEXT_FONT: Handle<Font> = uuid_handle!("6a1c5e0b-3f7d-4a8e-9b21-5c4d7e8f9a01");
/// The font of the names and the labels, rustcraft regular too, built into the game.
pub const TEXT_MEDIUM_FONT: Handle<Font> = uuid_handle!("6a1c5e0b-3f7d-4a8e-9b21-5c4d7e8f9a02");

/// The text font at `size`: what is read rather than pressed.
pub fn text_font(size: f32) -> TextFont {
    TextFont {
        font: TEXT_FONT.into(),
        font_size: px(size).into(),
        ..default()
    }
}

/// The font of the names and the labels at `size`.
pub fn label_font(size: f32) -> TextFont {
    TextFont {
        font: TEXT_MEDIUM_FONT.into(),
        font_size: px(size).into(),
        ..default()
    }
}

/// The font of a text of `size` in a screen: the display font `display` for a title, from `font_l`
/// up; the text font below it, the labels' from `font_m` (the names, the labels). All of them are
/// rustcraft regular in the game. Buttons, tabs and the figures of the HUD
/// take the display font of their own.
pub fn reading_font(display: &Handle<Font>, size: f32) -> TextFont {
    use super::theme;
    if size >= theme::font_l() {
        TextFont {
            font: display.clone().into(),
            font_size: px(size).into(),
            ..default()
        }
    } else if size >= theme::font_m() {
        label_font(size)
    } else {
        text_font(size)
    }
}

pub fn plugin(app: &mut App) {
    if app.world().contains_resource::<Assets<Font>>() {
        let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
        for (handle, bytes) in [
            (
                &TEXT_FONT,
                &include_bytes!("../../../../assets/fonts/rustcraft-regular.otf")[..],
            ),
            (
                &TEXT_MEDIUM_FONT,
                &include_bytes!("../../../../assets/fonts/rustcraft-regular.otf")[..],
            ),
        ] {
            let _ = fonts.insert(handle.id(), Font::from_bytes(bytes.to_vec()));
        }
    }
    app.add_systems(Startup, (load_fallbacks, keep_fonts))
        .add_systems(
            Update,
            register_fallbacks.run_if(|fonts: Option<Res<FallbackFonts>>| {
                fonts.is_some_and(|f| !f.all_registered())
            }),
        );
}

fn load_fallbacks(mut commands: Commands, assets: Option<Res<AssetServer>>) {
    if let Some(assets) = assets {
        commands.insert_resource(FallbackFonts {
            _handles: FALLBACKS
                .iter()
                .map(|&(path, _, _)| assets.load(path))
                .collect(),
            registered: [false; FALLBACKS.len()],
        });
    }
}

fn keep_fonts(mut commands: Commands, assets: Option<Res<AssetServer>>) {
    if let Some(assets) = assets {
        commands.insert_resource(KeptFonts {
            _handles: [
                assets.load(super::assets::FONT_PATH),
                assets.load(super::assets::TEXT_FONT_PATH),
                assets.load(super::assets::TEXT_MEDIUM_FONT_PATH),
                assets.load(super::assets::MONO_FONT_PATH),
            ],
        });
    }
}

/// Once a font of `FALLBACKS` is in the collection of the text engine, makes it the fallback of
/// its scripts, in the order of `FALLBACKS`: the accents before the CJK font for the punctuation.
fn register_fallbacks(mut fonts: ResMut<FallbackFonts>, font_cx: Option<ResMut<FontCx>>) {
    let Some(mut font_cx) = font_cx else {
        return;
    };
    for (index, &(_, name, scripts)) in FALLBACKS.iter().enumerate() {
        if fonts.registered[index] {
            continue;
        }
        // a later font waits for those before it, so that the order of a shared script holds
        if fonts.registered[..index].iter().any(|&done| !done) {
            return;
        }
        let Some(family) = font_cx.collection.family_id(name) else {
            return;
        };
        for &script in scripts {
            font_cx
                .collection
                .append_fallbacks(Script::from_bytes(script), std::iter::once(family));
        }
        fonts.registered[index] = true;
    }
}

/// Whether the text engine falls back on the fonts of `FALLBACKS` yet: a text laid out before
/// does not.
#[cfg(test)]
pub fn fallbacks_registered(world: &World) -> bool {
    world
        .get_resource::<FallbackFonts>()
        .is_some_and(FallbackFonts::all_registered)
}
