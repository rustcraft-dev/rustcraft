//! Talking to Claude by voice, in a build with the feature `voice`: the key held
//! (`GameAction::TalkToClaudeByVoice`) records the microphone and opens the drawer on Claude;
//! released, whisper.cpp writes what was said (`super::whisper`, on a thread of its own: it takes
//! seconds), and the text goes in the field of the drawer, to be read over and sent. Nothing is
//! sent by itself: a word heard wrong would cost a turn of Claude.
//!
//! A line over the field says where it is, and what is missing: the program, the model, the
//! microphone.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::text::EditableText;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SizedSample};
use shared::claude::MAIN_THREAD;
use shared::GameFolderPaths;

use super::panel::{ClaudePanel, MessageField};
use super::threads::{ClaudeThreads, View};
use super::whisper::{self, Failure, Missing, VoiceSettings, Whisper, MAX_SECONDS, WHISPER_DIR};
use crate::i18n::{language, tr, trf};
use crate::input::data::GameAction;
use crate::input::keyboard::{is_action_just_pressed, is_action_pressed};
use crate::network::session::SessionOrigin;
use crate::state::{GameSet, GameState, KeyMap};
use crate::ui::assets::FONT_PATH;
use crate::ui::hud::UIMode;
use crate::ui::theme;
use crate::ui::widgets::text_field;

/// A recording shorter than this is a key brushed, not words: nothing is written.
const SHORTEST_SECS: f32 = 0.3;
/// The recording whisper reads, in the folder of whisper.
const RECORDING: &str = "last.wav";

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Voice>()
        .add_systems(OnExit(GameState::Game), |mut commands: Commands| {
            commands.insert_resource(Voice::default());
        })
        .add_systems(
            Update,
            (push_to_talk, receive_text, show_line)
                .chain()
                .after(GameSet::UiMode)
                .after(super::panel::show_panel)
                .run_if(in_state(GameState::Game)),
        );
}

/// Where the voice is.
#[derive(Clone, Debug, PartialEq)]
enum Status {
    Listening,
    Writing,
    /// What went wrong, in words, until the next recording or the drawer closes.
    Told(String),
}

/// The voice of the player: what records, what writes, and the words waiting for the field.
#[derive(Resource, Default)]
struct Voice {
    recording: Option<Recording>,
    /// What whisper writes, from its thread (in a `Mutex`, for the resource to be shared).
    writing: Option<Mutex<Receiver<Result<String, Failure>>>>,
    /// Words written while no field was open, for the field of the drawer that opens.
    words: Option<String>,
    status: Option<Status>,
}

/// What the microphone heard so far, from the thread that records.
#[derive(Default)]
struct Heard {
    samples: Vec<f32>,
    channels: u16,
    rate: u32,
    /// Why there is nothing to record from.
    error: Option<String>,
}

/// A recording under way: its thread holds the stream of cpal, which cannot leave it.
struct Recording {
    stop: Arc<AtomicBool>,
    heard: Arc<Mutex<Heard>>,
    thread: Option<JoinHandle<()>>,
}

impl Recording {
    fn start() -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let heard = Arc::new(Mutex::new(Heard::default()));
        let thread = {
            let (stop, heard) = (stop.clone(), heard.clone());
            std::thread::Builder::new()
                .name("voice".into())
                .spawn(move || {
                    if let Err(err) = record(&stop, &heard) {
                        if let Ok(mut heard) = heard.lock() {
                            heard.error = Some(err);
                        }
                    }
                })
                .ok()
        };
        Self {
            stop,
            heard,
            thread,
        }
    }

    /// Stops the stream, and gives what was heard.
    fn finish(mut self) -> Heard {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        std::mem::take(&mut *self.heard.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// How many seconds it has heard.
    fn seconds(&self) -> f32 {
        let heard = self.heard.lock().unwrap_or_else(|e| e.into_inner());
        let per_second = heard.rate as f32 * f32::from(heard.channels.max(1));
        if per_second > 0.0 {
            heard.samples.len() as f32 / per_second
        } else {
            0.0
        }
    }
}

/// A recording dropped unfinished, as the game is left with the key held, lets go of the
/// microphone.
impl Drop for Recording {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Records the default microphone into `heard` until `stop`.
fn record(stop: &AtomicBool, heard: &Arc<Mutex<Heard>>) -> Result<(), String> {
    let device = cpal::default_host()
        .default_input_device()
        .ok_or_else(|| "no input device".to_string())?;
    let config = device.default_input_config().map_err(|e| e.to_string())?;
    if let Ok(mut heard) = heard.lock() {
        heard.channels = config.channels();
        heard.rate = config.sample_rate();
    }
    let format = config.sample_format();
    let config = config.config();
    let stream = match format {
        cpal::SampleFormat::F32 => stream::<f32>(&device, &config, heard),
        cpal::SampleFormat::I16 => stream::<i16>(&device, &config, heard),
        cpal::SampleFormat::U16 => stream::<u16>(&device, &config, heard),
        cpal::SampleFormat::I32 => stream::<i32>(&device, &config, heard),
        cpal::SampleFormat::I8 => stream::<i8>(&device, &config, heard),
        cpal::SampleFormat::U8 => stream::<u8>(&device, &config, heard),
        cpal::SampleFormat::F64 => stream::<f64>(&device, &config, heard),
        other => return Err(format!("unsupported sample format {other}")),
    }?;
    stream.play().map_err(|e| e.to_string())?;
    while !stop.load(Ordering::Relaxed) {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    Ok(())
}

/// The stream of the microphone, its samples in `T` kept as `f32`.
fn stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    heard: &Arc<Mutex<Heard>>,
) -> Result<cpal::Stream, String>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let heard = heard.clone();
    // a little over the longest recording, whatever the rate
    let most =
        (config.sample_rate as usize) * usize::from(config.channels) * (MAX_SECONDS as usize + 1);
    device
        .build_input_stream(
            config,
            move |data: &[T], _: &cpal::InputCallbackInfo| {
                if let Ok(mut heard) = heard.lock() {
                    let room = most.saturating_sub(heard.samples.len());
                    heard
                        .samples
                        .extend(data.iter().take(room).map(|&s| f32::from_sample_(s)));
                }
            },
            |err| warn!("Voice: {err}"),
            None,
        )
        .map_err(|e| e.to_string())
}

/// The folder of whisper in the game folder.
fn whisper_dir(paths: &GameFolderPaths) -> PathBuf {
    paths.game_folder_path.join(WHISPER_DIR)
}

/// The key held records, in a world of the player's own, over the game or the drawer; released,
/// hands the recording to whisper.
#[allow(clippy::too_many_arguments)]
fn push_to_talk(
    keys: Res<ButtonInput<KeyCode>>,
    key_map: Res<KeyMap>,
    ui_mode: Option<Res<UIMode>>,
    origin: Option<Res<SessionOrigin>>,
    panels: Query<(), With<ClaudePanel>>,
    paths: Option<Res<GameFolderPaths>>,
    mut threads: ResMut<ClaudeThreads>,
    mut voice: ResMut<Voice>,
) {
    let held = is_action_pressed(GameAction::TalkToClaudeByVoice, &keys, &key_map);
    let Some(recording) = &voice.recording else {
        // Claude plays in the worlds of this computer only, and over the game alone
        let own_world = origin.as_deref().is_none_or(SessionOrigin::is_world);
        let free = !panels.is_empty() || ui_mode.is_some_and(|mode| *mode == UIMode::Closed);
        // what went wrong is told until the drawer closes
        if panels.is_empty() && matches!(voice.status, Some(Status::Told(_))) {
            voice.status = None;
        }
        let pressed = is_action_just_pressed(GameAction::TalkToClaudeByVoice, &keys, &key_map);
        if pressed && own_world && free && voice.writing.is_none() {
            voice.recording = Some(Recording::start());
            voice.status = Some(Status::Listening);
            if panels.is_empty() {
                threads.show = Some(View::Thread(MAIN_THREAD));
                threads.opener = None;
                threads.write = true;
            }
        }
        return;
    };
    if held && recording.seconds() < MAX_SECONDS as f32 {
        return;
    }
    let Some(recording) = voice.recording.take() else {
        return;
    };
    let heard = recording.finish();
    voice.status = None;
    if let Some(error) = heard.error {
        warn!("Voice: {error}");
        voice.status = Some(Status::Told(tr("claude.voice.no_microphone").to_string()));
        return;
    }
    let samples = whisper::mono_16k(&heard.samples, heard.channels, heard.rate);
    if (samples.len() as f32) < SHORTEST_SECS * whisper::SAMPLE_RATE as f32 {
        return;
    }
    let Some(paths) = paths else {
        return;
    };
    let dir = whisper_dir(&paths);
    let settings = VoiceSettings::load(&dir);
    let found = Whisper::find(&dir, &settings, std::env::var_os("PATH"), language().code());
    let whisper = match found {
        Ok(whisper) => whisper,
        Err(missing) => {
            voice.status = Some(Status::Told(missing_words(&missing, &dir)));
            return;
        }
    };
    let wav = dir.join(RECORDING);
    let written = std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&wav, whisper::wav_bytes(&samples)));
    if let Err(err) = written {
        voice.status = Some(Status::Told(failed_words(&err.to_string())));
        return;
    }
    let (send, receive) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("whisper".into())
        .spawn(move || {
            let _ = send.send(whisper.transcribe(&wav));
        });
    match spawned {
        Ok(_) => {
            voice.writing = Some(Mutex::new(receive));
            voice.status = Some(Status::Writing);
        }
        Err(err) => voice.status = Some(Status::Told(failed_words(&err.to_string()))),
    }
}

/// What the player reads of what is missing.
fn missing_words(missing: &Missing, dir: &Path) -> String {
    match missing {
        Missing::Program => trf(
            "claude.voice.no_program",
            &[("file", &dir.join(whisper::SETTINGS_FILE).display())],
        ),
        Missing::Model => trf("claude.voice.no_model", &[("folder", &dir.display())]),
    }
}

fn failed_words(reason: &str) -> String {
    trf("claude.voice.failed", &[("reason", &reason)])
}

/// Puts the words whisper wrote in the field of the drawer, after what it holds, and opens the
/// drawer on Claude if it closed meanwhile.
fn receive_text(
    mut voice: ResMut<Voice>,
    mut threads: ResMut<ClaudeThreads>,
    panels: Query<(), With<ClaudePanel>>,
    mut fields: Query<(Entity, &mut EditableText), With<MessageField>>,
    mut focus: ResMut<InputFocus>,
) {
    let written = voice.writing.as_ref().map(|writing| {
        writing
            .lock()
            .map_or(Err(TryRecvError::Disconnected), |writing| {
                writing.try_recv()
            })
    });
    if let Some(written) = written {
        match written {
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                voice.writing = None;
                voice.status = None;
            }
            Ok(written) => {
                voice.writing = None;
                voice.status = None;
                match written {
                    Ok(words) => voice.words = Some(words),
                    Err(Failure::Failed(reason)) => {
                        voice.status = Some(Status::Told(failed_words(&reason)));
                    }
                    Err(Failure::Silence) => {
                        voice.status = Some(Status::Told(tr("claude.voice.silence").to_string()));
                    }
                }
            }
        }
    }
    let Some(words) = voice.words.take() else {
        return;
    };
    let Some((input, mut text)) = fields.iter_mut().next() else {
        // the field comes with the drawer, a frame or two after it is asked for
        if panels.is_empty() && threads.show.is_none() {
            threads.show = Some(View::Thread(MAIN_THREAD));
            threads.opener = None;
            threads.write = true;
        }
        voice.words = Some(words);
        return;
    };
    let before = text.value().to_string().trim_end().to_string();
    let joined = if before.is_empty() {
        words
    } else {
        format!("{before} {words}")
    };
    text_field::set_text(&mut text, &joined);
    focus.set(input, FocusCause::Navigated);
}

/// The line over the field that says where the voice is.
#[derive(Component)]
pub struct VoiceLine;

/// Shows the status of the voice over the field of the drawer, or takes the line away.
#[allow(clippy::too_many_arguments)]
fn show_line(
    voice: Res<Voice>,
    panels: Query<&ClaudePanel>,
    fields: Query<Entity, With<MessageField>>,
    parents: Query<&ChildOf>,
    mut lines: Query<(Entity, &mut Text), With<VoiceLine>>,
    children: Query<&Children>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    let wanted = match &voice.status {
        None => None,
        Some(Status::Listening) => Some(tr("claude.voice.listening").to_string()),
        Some(Status::Writing) => Some(tr("claude.voice.transcribing").to_string()),
        Some(Status::Told(words)) => Some(words.clone()),
    };
    let Some(wanted) = wanted else {
        for (line, _) in &lines {
            commands.entity(line).despawn();
        }
        return;
    };
    if let Some((_, mut text)) = lines.iter_mut().next() {
        if text.0 != wanted {
            text.0 = wanted;
        }
        return;
    }
    let (Some(panel), Some(field)) = (panels.iter().next(), fields.iter().next()) else {
        return;
    };
    let content = panel.panel;
    // the row of the field: the ancestor of its input right under the content of the drawer
    let Some(foot) = std::iter::successors(Some(field), |&entity| {
        parents.get(entity).ok().map(ChildOf::parent)
    })
    .find(|&entity| {
        parents
            .get(entity)
            .is_ok_and(|parent| parent.parent() == content)
    }) else {
        return;
    };
    let at = children
        .get(content)
        .ok()
        .and_then(|children| children.iter().position(|child| child == foot))
        .unwrap_or(0);
    let line = commands
        .spawn((
            VoiceLine,
            Name::new("Voice"),
            super::text(
                wanted,
                assets.load(FONT_PATH),
                theme::font_s(),
                theme::muted(),
            ),
            Node::default(),
        ))
        .id();
    commands.entity(content).insert_children(at, &[line]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: the microphone stayed open until the end of the process when the game was
    /// left with the talk key held.
    #[test]
    fn a_recording_dropped_unfinished_stops_its_thread() {
        let stop = Arc::new(AtomicBool::new(false));
        drop(Recording {
            stop: stop.clone(),
            heard: Arc::default(),
            thread: None,
        });
        assert!(stop.load(Ordering::Relaxed));
    }
}
