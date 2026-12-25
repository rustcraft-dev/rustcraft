//! What the voice of the player (`super::voice`) is written by: the program of whisper.cpp the
//! player installed (`whisper-cli`), run on a WAV of 16 kHz mono, with a model the player put in
//! `<game folder>/agent/whisper/`. Nothing here records: the sound comes in as samples.
//!
//! `<game folder>/agent/whisper/voice.json`, optional, names another program, model or language:
//!
//! ```json
//! { "program": "/opt/whisper.cpp/build/bin/whisper-cli", "model": "ggml-small.bin", "language": "fr", "threads": 4 }
//! ```
//!
//! A program without a folder is looked for on `PATH`; a model without one, in the folder of
//! whisper. Without them, the first of `PROGRAMS` on `PATH` and the largest `ggml-*.bin` of the
//! folder; the language of the game.

// the tests build it without the feature, which alone uses all of it
#![cfg_attr(not(feature = "voice"), allow(dead_code))]

use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::Deserialize;

/// The rate whisper.cpp reads.
pub const SAMPLE_RATE: u32 = 16_000;
/// The most seconds kept of one recording: whisper reads 30 s at a time.
pub const MAX_SECONDS: u32 = 30;
/// The folder of whisper in the game folder: the models, the settings, the last recording.
pub const WHISPER_DIR: &str = "agent/whisper";
/// The settings file in the folder of whisper.
pub const SETTINGS_FILE: &str = "voice.json";
/// The names the program of whisper.cpp has in the packages, looked for on `PATH` in this order.
pub const PROGRAMS: [&str; 3] = ["whisper-cli", "whisper-cpp", "whisper.cpp"];
/// The longest a transcription may take before the program is stopped.
const TIMEOUT: Duration = Duration::from_secs(120);

/// What the player set in `voice.json`.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct VoiceSettings {
    pub program: Option<PathBuf>,
    pub model: Option<PathBuf>,
    /// A code of whisper: `fr`, `en`, `auto`...
    pub language: Option<String>,
    pub threads: Option<u32>,
}

impl VoiceSettings {
    /// The settings in the folder `dir` of whisper, the defaults without a file or with one that
    /// cannot be read.
    pub fn load(dir: &Path) -> Self {
        std::fs::read_to_string(dir.join(SETTINGS_FILE))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }
}

/// What the game cannot transcribe without.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Missing {
    /// No program of whisper.cpp: on `PATH`, or where `voice.json` says.
    Program,
    /// No model in the folder of whisper, or not where `voice.json` says.
    Model,
}

/// Why a transcription gave no text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The program could not be run, failed, or took too long: what it said last.
    Failed(String),
    /// It heard nothing it could write.
    Silence,
}

/// The program and the model that write the voice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Whisper {
    pub program: PathBuf,
    pub model: PathBuf,
    pub language: String,
    pub threads: Option<u32>,
}

impl Whisper {
    /// The program and the model the settings name, or found: `dir` is the folder of whisper,
    /// `path` the `PATH` of the system, `language` that of the game.
    pub fn find(
        dir: &Path,
        settings: &VoiceSettings,
        path: Option<OsString>,
        language: &str,
    ) -> Result<Whisper, Missing> {
        let program = match &settings.program {
            Some(program) if program.components().count() > 1 => {
                Some(program.clone()).filter(|program| program.is_file())
            }
            Some(program) => on_path(program.as_os_str(), path.as_ref()),
            None => PROGRAMS
                .iter()
                .find_map(|name| on_path(name.as_ref(), path.as_ref())),
        }
        .ok_or(Missing::Program)?;
        let model = match &settings.model {
            Some(model) => Some(dir.join(model)).filter(|model| model.is_file()),
            None => largest_model(dir),
        }
        .ok_or(Missing::Model)?;
        let language = settings
            .language
            .clone()
            .filter(|language| is_language(language))
            .unwrap_or_else(|| language.to_string());
        Ok(Whisper {
            program,
            model,
            language,
            threads: settings.threads,
        })
    }

    /// The command that writes the recording `wav` on its output, without times or logs.
    pub fn command(&self, wav: &Path) -> Command {
        let mut command = Command::new(&self.program);
        command.arg("-m").arg(&self.model).arg("-f").arg(wav).args([
            "-l",
            &self.language,
            "-nt",
            "-np",
        ]);
        if let Some(threads) = self.threads {
            command.args(["-t", &threads.to_string()]);
        }
        command
    }

    /// Writes the recording `wav`: blocks for the seconds it takes, never on a system of Bevy.
    pub fn transcribe(&self, wav: &Path) -> Result<String, Failure> {
        let mut child = self
            .command(wav)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|err| Failure::Failed(err.to_string()))?;
        // the pipes are read beside, for a full one not to hold the program
        let pipe = |reader: Option<Box<dyn Read + Send>>| {
            std::thread::spawn(move || {
                let mut text = String::new();
                if let Some(mut reader) = reader {
                    let _ = reader.read_to_string(&mut text);
                }
                text
            })
        };
        let stdout = pipe(child.stdout.take().map(|out| Box::new(out) as _));
        let stderr = pipe(child.stderr.take().map(|err| Box::new(err) as _));
        let started = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if started.elapsed() > TIMEOUT => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(Failure::Failed(format!("{}s", TIMEOUT.as_secs())));
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(20)),
                Err(err) => return Err(Failure::Failed(err.to_string())),
            }
        };
        let stdout = stdout.join().unwrap_or_default();
        let stderr = stderr.join().unwrap_or_default();
        if !status.success() {
            let said = stderr.lines().rev().find(|line| !line.trim().is_empty());
            return Err(Failure::Failed(said.map_or_else(
                || status.to_string(),
                |line| line.trim().to_string(),
            )));
        }
        let text = read_output(&stdout);
        if text.is_empty() {
            Err(Failure::Silence)
        } else {
            Ok(text)
        }
    }
}

/// Whether `language` may be handed to `-l`: a short code of letters.
fn is_language(language: &str) -> bool {
    (2..=8).contains(&language.len()) && language.chars().all(|c| c.is_ascii_alphabetic())
}

/// The program `name` in a folder of `path`.
fn on_path(name: &std::ffi::OsStr, path: Option<&OsString>) -> Option<PathBuf> {
    let path = path?;
    std::env::split_paths(path).find_map(|dir| {
        let found = dir.join(name);
        if found.is_file() {
            return Some(found);
        }
        // added to the name: `whisper.cpp` has a dot of its own
        let mut exe = found.into_os_string();
        exe.push(std::env::consts::EXE_SUFFIX);
        let exe = PathBuf::from(exe);
        (cfg!(windows) && exe.is_file()).then_some(exe)
    })
}

/// The largest `ggml-*.bin` of `dir`: of the models the player downloaded, the best.
fn largest_model(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name.starts_with("ggml-") && name.ends_with(".bin")
        })
        .filter_map(|entry| Some((entry.metadata().ok()?.len(), entry.path())))
        .max()
        .map(|(_, path)| path)
}

/// The text of what whisper wrote on its output: its lines joined, without the times of the
/// segments, if any, nor the marks of what is not speech (`[BLANK_AUDIO]`, `(music)`).
pub fn read_output(output: &str) -> String {
    let mut words = Vec::new();
    for line in output.lines() {
        let mut rest = line.trim();
        // "[00:00:00.000 --> 00:00:02.000]   Hello"
        if rest.starts_with('[') && rest.contains("-->") {
            rest = rest.split_once(']').map_or("", |(_, text)| text);
        }
        let mut kept = String::new();
        let mut depth = 0usize;
        for c in rest.chars() {
            match c {
                '[' | '(' => depth += 1,
                ']' | ')' if depth > 0 => depth -= 1,
                _ if depth == 0 => kept.push(c),
                _ => {}
            }
        }
        words.extend(kept.split_whitespace().map(str::to_string));
    }
    words.join(" ")
}

/// The samples of a recording, `channels` interleaved at `rate`, in one channel at
/// `SAMPLE_RATE`, `MAX_SECONDS` at most.
pub fn mono_16k(samples: &[f32], channels: u16, rate: u32) -> Vec<f32> {
    let channels = usize::from(channels.max(1));
    let mono: Vec<f32> = samples
        .chunks(channels)
        .map(|frame| frame.iter().sum::<f32>() / frame.len() as f32)
        .collect();
    let most = (SAMPLE_RATE * MAX_SECONDS) as usize;
    if rate == SAMPLE_RATE || rate == 0 || mono.is_empty() {
        return mono.into_iter().take(most).collect();
    }
    let step = f64::from(rate) / f64::from(SAMPLE_RATE);
    let len = ((mono.len() as f64 / step) as usize).min(most);
    (0..len)
        .map(|i| {
            let at = i as f64 * step;
            let before = at as usize;
            let after = (before + 1).min(mono.len() - 1);
            let part = (at - before as f64) as f32;
            mono[before] * (1.0 - part) + mono[after] * part
        })
        .collect()
}

/// A WAV of `samples`, mono at `SAMPLE_RATE`, in 16 bits: what whisper.cpp reads.
pub fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + samples.len() * 2);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    // PCM, one channel
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        let sample = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tone of `seconds` at `rate`, in `channels`.
    fn tone(seconds: f32, rate: u32, channels: u16) -> Vec<f32> {
        let frames = (seconds * rate as f32) as usize;
        (0..frames)
            .flat_map(|i| {
                let v = (i as f32 * 440.0 * std::f32::consts::TAU / rate as f32).sin() * 0.5;
                std::iter::repeat_n(v, usize::from(channels))
            })
            .collect()
    }

    /// The bug: whisper.cpp refuses the file, or reads it at the wrong speed.
    #[test]
    fn the_recording_is_a_wav_of_16_khz_mono_in_16_bits() {
        let samples = mono_16k(&tone(1.0, 48_000, 2), 2, 48_000);
        let wav = wav_bytes(&samples);
        let u16_at = |at: usize| u16::from_le_bytes([wav[at], wav[at + 1]]);
        let u32_at = |at: usize| u32::from_le_bytes(wav[at..at + 4].try_into().unwrap());
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..16], b"WAVEfmt ");
        assert_eq!(u16_at(20), 1, "PCM");
        assert_eq!(u16_at(22), 1, "mono");
        assert_eq!(u32_at(24), SAMPLE_RATE);
        assert_eq!(u16_at(34), 16);
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(u32_at(40) as usize, wav.len() - 44);
        assert_eq!(u32_at(4) as usize, wav.len() - 8);
    }

    /// The bug: a recording at the rate of the microphone keeps its length once at 16 kHz, and a
    /// long one is cut, not sent whole.
    #[test]
    fn a_recording_keeps_its_length_at_16_khz_and_a_long_one_is_cut() {
        for (rate, channels) in [(48_000, 2), (44_100, 1), (SAMPLE_RATE, 1)] {
            let samples = mono_16k(&tone(2.0, rate, channels), channels, rate);
            let seconds = samples.len() as f32 / SAMPLE_RATE as f32;
            assert!((seconds - 2.0).abs() < 0.01, "{rate} Hz: {seconds} s");
            assert!(samples.iter().all(|s| s.abs() <= 0.5 + 1e-3));
        }
        let long = mono_16k(&tone(MAX_SECONDS as f32 + 5.0, 48_000, 1), 1, 48_000);
        assert!(long.len() <= (SAMPLE_RATE * MAX_SECONDS) as usize);
    }

    /// The bug: the marks of silence or the times of the segments reach the field of Claude.
    #[test]
    fn the_text_of_whisper_comes_without_its_marks_and_times() {
        let said = " Build me a tower\n [BLANK_AUDIO]\n(music) near the river.\n";
        assert_eq!(read_output(said), "Build me a tower near the river.");
        let timed = "[00:00:00.000 --> 00:00:02.000]   Bonjour Claude\n";
        assert_eq!(read_output(timed), "Bonjour Claude");
        assert_eq!(read_output("[BLANK_AUDIO]\n\n"), "");
    }

    /// The bug: the game names a program or a model that is not there, or misses one that is.
    #[test]
    fn the_program_and_the_model_are_found_or_told_missing() {
        let bin = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = Some(bin.path().as_os_str().to_owned());
        let none = VoiceSettings::default();
        assert_eq!(
            Whisper::find(dir.path(), &none, path.clone(), "fr"),
            Err(Missing::Program)
        );
        std::fs::write(bin.path().join(PROGRAMS[1]), "").unwrap();
        assert_eq!(
            Whisper::find(dir.path(), &none, path.clone(), "fr"),
            Err(Missing::Model)
        );
        std::fs::write(dir.path().join("ggml-tiny.bin"), [0; 10]).unwrap();
        std::fs::write(dir.path().join("ggml-small.bin"), [0; 100]).unwrap();
        std::fs::write(dir.path().join("notes.bin"), [0; 1000]).unwrap();
        let found = Whisper::find(dir.path(), &none, path.clone(), "fr").unwrap();
        assert_eq!(found.program, bin.path().join(PROGRAMS[1]));
        assert_eq!(
            found.model,
            dir.path().join("ggml-small.bin"),
            "the largest"
        );
        assert_eq!(found.language, "fr", "the language of the game");
        // what voice.json names, or nothing when it is not there
        let named = VoiceSettings {
            model: Some("ggml-tiny.bin".into()),
            language: Some("en".into()),
            ..VoiceSettings::default()
        };
        let found = Whisper::find(dir.path(), &named, path.clone(), "fr").unwrap();
        assert_eq!(found.model, dir.path().join("ggml-tiny.bin"));
        assert_eq!(found.language, "en");
        let elsewhere = VoiceSettings {
            program: Some(dir.path().join("whisper-cli")),
            ..VoiceSettings::default()
        };
        assert_eq!(
            Whisper::find(dir.path(), &elsewhere, path, "fr"),
            Err(Missing::Program)
        );
    }

    /// A fake whisper-cli in `bin`: writes `script` as a shell program.
    #[cfg(unix)]
    fn fake_program(bin: &Path, script: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let program = bin.join("whisper-cli");
        std::fs::write(&program, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        program
    }

    fn whisper(program: PathBuf, dir: &Path) -> Whisper {
        Whisper {
            program,
            model: dir.join("ggml-base.bin"),
            language: "fr".into(),
            threads: None,
        }
    }

    /// The bug: the program is given the wrong file, model or language, or its answer is lost.
    #[cfg(unix)]
    #[test]
    fn the_program_gets_the_recording_and_its_answer_is_the_text() {
        let dir = tempfile::tempdir().unwrap();
        let args = dir.path().join("args");
        let program = fake_program(
            dir.path(),
            &format!(
                "printf '%s\\n' \"$@\" > '{}'\necho ' [BLANK_AUDIO]'\necho ' Une tour ici.'",
                args.display()
            ),
        );
        let wav = dir.path().join("said.wav");
        std::fs::write(&wav, wav_bytes(&[0.0; 160])).unwrap();
        let whisper = whisper(program, dir.path());
        assert_eq!(whisper.transcribe(&wav).as_deref(), Ok("Une tour ici."));
        let given: Vec<String> = std::fs::read_to_string(&args)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect();
        let after = |flag: &str| {
            let at = given.iter().position(|arg| arg == flag).expect(flag);
            given[at + 1].clone()
        };
        assert_eq!(after("-f"), wav.display().to_string());
        assert_eq!(after("-m"), whisper.model.display().to_string());
        assert_eq!(after("-l"), "fr");
    }

    /// The bug: a program that fails, or hears nothing, leaves an empty field without a word, or
    /// a mark of silence in it.
    #[cfg(unix)]
    #[test]
    fn a_program_that_fails_or_hears_nothing_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let wav = dir.path().join("said.wav");
        std::fs::write(&wav, wav_bytes(&[0.0; 160])).unwrap();
        let failing = fake_program(dir.path(), "echo 'error: failed to load model' >&2\nexit 3");
        match whisper(failing, dir.path()).transcribe(&wav) {
            Err(Failure::Failed(said)) => assert!(said.contains("model"), "{said}"),
            other => panic!("{other:?}"),
        }
        let silent = fake_program(dir.path(), "echo ' [BLANK_AUDIO]'");
        assert_eq!(
            whisper(silent, dir.path()).transcribe(&wav),
            Err(Failure::Silence)
        );
        let gone = whisper(dir.path().join("nothing"), dir.path());
        assert!(matches!(gone.transcribe(&wav), Err(Failure::Failed(_))));
    }
}
