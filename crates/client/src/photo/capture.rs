//! The shot: the left button, the camera raised, takes the screen of the frame, drawn
//! without the viewfinder (`viewfinder::hide_the_hud`). A task crops it to the frame, develops
//! it on the film, shrinks it to a print and writes it as a JPEG, which goes to the server
//! (`PhotoRequest::Print`); the full-size shot is saved as a PNG negative in the game folder.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::tasks::{futures::check_ready, AsyncComputeTaskPool, Task};
use bevy_renet::RenetClient;
use image::buffer::ConvertBuffer;
use image::{imageops, RgbImage, RgbaImage};
use shared::features::FeatureCodec;
use shared::messages::ClientToServerMessage;
use shared::paths::GameFolderPaths;
use shared::players::{Inventory, Player};
use shared::world::photos::{
    Film, PhotoRequest, PrintRefusal, MAX_PRINT_BYTES, PRINT_HEIGHT, PRINT_WIDTH,
};
use shared::world::WorldRules;

use super::film::{develop, resized};
use super::viewfinder::{frame_rect, paper, sound, Viewfinder};
use crate::audio::PlayNamedSound;
use crate::camera::CameraController;
use crate::i18n::{tr, trf};
use crate::images::srgb_image;
use crate::network::SendGameMessageExtension;
use crate::player::CurrentPlayerMarker;

/// The folder of the negatives, in the game folder.
pub const NEGATIVES_FOLDER: &str = "photos";
/// The shortest time between two shots, in seconds: the film winds on.
const WIND_ON: f32 = 0.8;
/// The most frames a shot waits for the screen before it is given up.
const MAX_EXPOSURE_FRAMES: u32 = 30;
/// The qualities a print is written at, the first whose JPEG is light enough.
const QUALITIES: [u8; 5] = [88, 80, 70, 60, 50];

/// How a shot was taken.
#[derive(Clone, Copy, Debug)]
struct Exposure {
    film: Film,
    focal: u16,
    eye: Vec3,
    rotation: Quat,
}

/// A shot developed: its print, as a picture and as a JPEG, and where its negative went.
struct Developed {
    exposure: Exposure,
    print: RgbaImage,
    jpeg: Option<Vec<u8>>,
    negative: Result<PathBuf, String>,
}

/// The shots on their way: the screen of the one being taken, those being developed, and the
/// prints sent to the server waiting for their ids.
#[derive(Resource, Default)]
pub struct Darkroom {
    captured: Arc<Mutex<Option<Image>>>,
    exposure: Option<Exposure>,
    developing: Vec<Task<Developed>>,
    /// The pictures of the prints sent, oldest first: each is that of the next print the server
    /// says it printed (`PhotoNews::Printed`).
    pub(super) awaiting: VecDeque<(Handle<Image>, RgbaImage)>,
    /// Whether the player was told where the negatives go.
    told_negatives: bool,
}

/// The lang key of the words of `refusal`.
pub(super) fn refusal_key(refusal: PrintRefusal) -> &'static str {
    match refusal {
        PrintRefusal::Off => "photo.refused.off",
        PrintRefusal::NoCamera => "photo.refused.no_camera",
        PrintRefusal::NoPaper => "photo.refused.no_paper",
        PrintRefusal::TooSoon => "photo.refused.too_soon",
        PrintRefusal::Unreadable => "photo.refused.unreadable",
    }
}

/// The left button, the camera raised, takes a shot: unless the film is still winding on, or
/// the shot could not be printed, which the shutter says by staying shut.
#[allow(clippy::too_many_arguments)]
pub fn shoot(
    mouse: Res<ButtonInput<MouseButton>>,
    inventory: Res<Inventory>,
    player: Query<&Player, With<CurrentPlayerMarker>>,
    rules: Option<Res<WorldRules>>,
    camera: Query<(&GlobalTransform, &RenderTarget), With<CameraController>>,
    time: Res<Time<Real>>,
    mut viewfinder: ResMut<Viewfinder>,
    mut darkroom: ResMut<Darkroom>,
    mut sounds: MessageWriter<PlayNamedSound>,
    mut commands: Commands,
) {
    if !viewfinder.raised() || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let now = time.elapsed_secs();
    let winding = viewfinder.shot_at.is_some_and(|at| now - at < WIND_ON);
    if viewfinder.exposing.is_some() || winding {
        return;
    }
    let creative = player
        .single()
        .is_ok_and(|player| player.game_mode.is_creative());
    let refusal = if rules.is_some_and(|rules| !rules.photography) {
        Some(PrintRefusal::Off)
    } else if !creative && paper(&inventory) == 0 {
        Some(PrintRefusal::NoPaper)
    } else {
        None
    };
    if let Some(refusal) = refusal {
        viewfinder.tell(tr(refusal_key(refusal)).to_string(), now);
        sounds.write(sound("camera/refused", 0.9, None));
        return;
    }
    let Ok((camera, target)) = camera.single() else {
        return;
    };
    darkroom.exposure = Some(Exposure {
        film: viewfinder.film,
        focal: viewfinder.focal,
        eye: camera.translation(),
        rotation: camera.rotation(),
    });
    viewfinder.exposing = Some(0);
    sounds.write(sound("camera/shutter", 1.0, None));
    // a cell of its own: the screen of a shot given up may still come, and is not this one's
    darkroom.captured = Arc::default();
    let captured = darkroom.captured.clone();
    // What the eye's camera draws into: the window, which the HUD hidden leaves to the world
    commands
        .spawn(Screenshot(target.clone()))
        .observe(move |shot: On<ScreenshotCaptured>| {
            if let Ok(mut captured) = captured.lock() {
                *captured = Some(shot.image.clone());
            }
        });
}

/// Takes the screen of the shot once captured, and sends it to be developed.
pub fn expose(
    time: Res<Time<Real>>,
    paths: Option<Res<GameFolderPaths>>,
    mut viewfinder: ResMut<Viewfinder>,
    mut darkroom: ResMut<Darkroom>,
    mut sounds: MessageWriter<PlayNamedSound>,
) {
    let Some(frames) = viewfinder.exposing else {
        return;
    };
    let screen = darkroom
        .captured
        .lock()
        .ok()
        .and_then(|mut captured| captured.take());
    let Some(screen) = screen else {
        if frames >= MAX_EXPOSURE_FRAMES {
            warn!("The screen of a shot never came: the shot is lost");
            viewfinder.exposing = None;
            darkroom.exposure = None;
        } else {
            viewfinder.exposing = Some(frames + 1);
        }
        return;
    };
    viewfinder.exposing = None;
    viewfinder.shot_at = Some(time.elapsed_secs());
    let Some(exposure) = darkroom.exposure.take() else {
        return;
    };
    sounds.write(sound("camera/advance", 0.6, None));
    let screen = match screen.try_into_dynamic() {
        Ok(picture) => picture.to_rgba8(),
        Err(err) => {
            warn!("Could not read the screen of a shot: {err}");
            return;
        }
    };
    let folder = paths.map(|paths| paths.game_folder_path.join(NEGATIVES_FOLDER));
    let task =
        AsyncComputeTaskPool::get().spawn(async move { develop_shot(screen, exposure, folder) });
    darkroom.developing.push(task);
}

/// Crops `screen` to the frame of the viewfinder and develops it: the print, written as a JPEG,
/// and the negative, full size, saved into `folder`.
fn develop_shot(screen: RgbaImage, exposure: Exposure, folder: Option<PathBuf>) -> Developed {
    let frame = frame_rect(UVec2::from(screen.dimensions()).as_vec2());
    let x = (frame.min.x.round().max(0.0) as u32).min(screen.width().saturating_sub(1));
    let y = (frame.min.y.round().max(0.0) as u32).min(screen.height().saturating_sub(1));
    let width = (frame.width().round() as u32).clamp(1, screen.width() - x);
    let height = (frame.height().round() as u32).clamp(1, screen.height() - y);
    let mut shot = imageops::crop_imm(&screen, x, y, width, height).to_image();
    let mut print = resized(&shot, PRINT_WIDTH, PRINT_HEIGHT);
    develop(&mut print, exposure.film);
    let jpeg = encode(&print);
    develop(&mut shot, exposure.film);
    let negative = match folder {
        Some(folder) => save_negative(&shot, &folder),
        None => Err("no game folder".to_string()),
    };
    Developed {
        exposure,
        print,
        jpeg,
        negative,
    }
}

/// `print` as a JPEG of at most `MAX_PRINT_BYTES`, at the best quality that fits.
pub(crate) fn encode(print: &RgbaImage) -> Option<Vec<u8>> {
    let rgb: RgbImage = print.convert();
    let (width, height) = (
        u16::try_from(print.width()).ok()?,
        u16::try_from(print.height()).ok()?,
    );
    for quality in QUALITIES {
        let mut jpeg = Vec::new();
        let encoder = jpeg_encoder::Encoder::new(&mut jpeg, quality);
        if let Err(err) = encoder.encode(&rgb, width, height, jpeg_encoder::ColorType::Rgb) {
            warn!("Could not write a print: {err}");
            return None;
        }
        if jpeg.len() <= MAX_PRINT_BYTES {
            return Some(jpeg);
        }
    }
    None
}

/// Saves `negative` as a PNG into `folder`, named by the local time: its path.
fn save_negative(negative: &RgbaImage, folder: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(folder).map_err(|err| err.to_string())?;
    let stamp = chrono::Local::now().format("%Y-%m-%d_%H.%M.%S").to_string();
    let path = (0..100)
        .map(|n| match n {
            0 => folder.join(format!("{stamp}.png")),
            n => folder.join(format!("{stamp}_{n}.png")),
        })
        .find(|path| !path.exists())
        .ok_or_else(|| "too many shots in one second".to_string())?;
    let rgb: RgbImage = negative.convert();
    rgb.save(&path).map_err(|err| err.to_string())?;
    Ok(path)
}

/// The picture of a print, for the UI and the world.
pub(super) fn print_image(print: &RgbaImage) -> Image {
    srgb_image(
        print.width(),
        print.height(),
        print.to_vec(),
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
}

/// Sends the shots developed to the server to be printed, and shows each in the viewfinder.
pub fn collect_developed(
    time: Res<Time<Real>>,
    mut darkroom: ResMut<Darkroom>,
    mut viewfinder: ResMut<Viewfinder>,
    mut images: ResMut<Assets<Image>>,
    mut client: Option<ResMut<RenetClient>>,
) {
    if darkroom.developing.is_empty() {
        return;
    }
    let mut developed = Vec::new();
    darkroom
        .developing
        .retain_mut(|task| match check_ready(task) {
            Some(shot) => {
                developed.push(shot);
                false
            }
            None => true,
        });
    let now = time.elapsed_secs();
    for shot in developed {
        match &shot.negative {
            Ok(path) if !darkroom.told_negatives => {
                darkroom.told_negatives = true;
                let folder = path.parent().unwrap_or(path).display().to_string();
                viewfinder.tell(trf("photo.saved", &[("path", &folder)]), now);
            }
            Ok(_) => {}
            Err(err) => warn!("Could not save the negative of a shot: {err}"),
        }
        let Some(jpeg) = shot.jpeg else {
            viewfinder.tell(tr(refusal_key(PrintRefusal::Unreadable)).to_string(), now);
            continue;
        };
        let Exposure {
            film,
            focal,
            eye,
            rotation,
        } = shot.exposure;
        let request = PhotoRequest::Print {
            jpeg,
            film,
            focal,
            eye,
            rotation,
        };
        match (request.encode(), client.as_deref_mut()) {
            (Ok(msg), Some(client)) => {
                client.send_game_message(ClientToServerMessage::Feature(msg))
            }
            (Err(err), _) => error!("{err}"),
            (_, None) => {}
        }
        let picture = images.add(print_image(&shot.print));
        darkroom.awaiting.push_back((picture.clone(), shot.print));
        viewfinder.preview = Some((picture, now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use shared::players::game_mode::GameMode;
    use shared::world::photos::jpeg_size;

    #[test]
    fn a_shot_is_cropped_to_the_frame_and_printed_as_a_jpeg_the_server_takes() {
        // A wide screen, its middle white and its sides black: the frame keeps the middle
        let (width, height) = (320u32, 120u32);
        let frame = frame_rect(Vec2::new(width as f32, height as f32));
        let screen = RgbaImage::from_fn(width, height, |x, _| {
            let x = x as f32 + 0.5;
            let c = if x > frame.min.x && x < frame.max.x {
                230
            } else {
                0
            };
            image::Rgba([c, c, c, 255])
        });
        let exposure = Exposure {
            film: Film::Colour,
            focal: 35,
            eye: Vec3::ZERO,
            rotation: Quat::IDENTITY,
        };
        let folder = tempfile::tempdir().unwrap();
        let developed = develop_shot(screen, exposure, Some(folder.path().to_path_buf()));
        let jpeg = developed.jpeg.expect("the print is written");
        assert!(jpeg.len() <= MAX_PRINT_BYTES);
        assert_eq!(jpeg_size(&jpeg), Some((PRINT_WIDTH, PRINT_HEIGHT)));
        // no black of the sides came into the print: its middle column is bright at both ends
        let column = |x: u32| developed.print.get_pixel(x, PRINT_HEIGHT / 2)[0];
        assert!(column(2) > 100 && column(PRINT_WIDTH - 3) > 100);
        // the negative is the whole frame, saved
        let negative = developed.negative.expect("the negative is saved");
        let saved = image::open(&negative).unwrap();
        assert_eq!(saved.height(), height);
        assert!((saved.width() as f32 - frame.width()).abs() <= 1.0);
    }

    /// A player in `mode` with no paper, its camera raised and the left button pressed.
    fn aiming(mode: GameMode) -> World {
        let mut world = World::new();
        let mut mouse = ButtonInput::default();
        mouse.press(MouseButton::Left);
        world.insert_resource(mouse);
        world.init_resource::<Inventory>();
        world.init_resource::<Time<Real>>();
        world.init_resource::<Darkroom>();
        world.init_resource::<Messages<PlayNamedSound>>();
        let mut viewfinder = Viewfinder::default();
        viewfinder.raised = true;
        world.insert_resource(viewfinder);
        world.spawn((
            CameraController::default(),
            GlobalTransform::default(),
            RenderTarget::default(),
        ));
        let player = Player {
            game_mode: mode,
            ..default()
        };
        world.spawn((player, CurrentPlayerMarker {}));
        world
    }

    /// Whether the left button takes a shot for a player in `mode` with no paper.
    fn shoots_without_paper(mode: GameMode) -> bool {
        let mut world = aiming(mode);
        world.run_system_once(shoot).unwrap();
        world.resource::<Viewfinder>().exposing.is_some()
    }

    #[test]
    fn the_late_screen_of_a_shot_given_up_is_not_that_of_the_next_one() {
        let mut world = aiming(GameMode::Creative);
        world.run_system_once(shoot).unwrap();
        let mut shots = world.query_filtered::<Entity, With<Screenshot>>();
        let given_up = shots.single(&world).unwrap();
        world.resource_mut::<Viewfinder>().exposing = None;
        world.run_system_once(shoot).unwrap();
        world.trigger(ScreenshotCaptured {
            entity: given_up,
            image: Image::default(),
        });
        assert!(world
            .resource::<Darkroom>()
            .captured
            .lock()
            .unwrap()
            .is_none());
        let next = shots.iter(&world).find(|shot| *shot != given_up).unwrap();
        world.trigger(ScreenshotCaptured {
            entity: next,
            image: Image::default(),
        });
        assert!(world
            .resource::<Darkroom>()
            .captured
            .lock()
            .unwrap()
            .is_some());
    }

    #[test]
    fn only_a_creative_player_shoots_without_paper() {
        assert!(shoots_without_paper(GameMode::Creative));
        assert!(!shoots_without_paper(GameMode::Survival));
    }
}
