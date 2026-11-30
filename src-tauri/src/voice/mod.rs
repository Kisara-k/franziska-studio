//! Voice: speech in and speech out as optional layers on the text agent. Speech is
//! recognized to text, the same agent answers, and its reply is spoken sentence by sentence.
//! Everything runs locally; text stays fully usable without it.

mod engine;

use crate::core::{Core, OpError, OpResult, parse};
use crate::jobs;
use crate::ops::{OpDef, Risk};
use crate::settings;
use engine::Cmd;
use futures_util::StreamExt;
use rusqlite::OptionalExtension;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};

const RELEASES: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download";
/// Speech recognition: Moonshine tiny (English), quantized.
const STT_DIR: &str = "sherpa-onnx-moonshine-tiny-en-quantized-2026-02-27";
/// Speech output: Kitten TTS nano (English, eight voices).
const TTS_DIR: &str = "kitten-nano-en-v0_1-fp16";
const LEXICON: &str = "lexicon-en-us.txt";

pub const VOICES: &[&str] = &[
    "Voice 1 (lower)",
    "Voice 2 (higher)",
    "Voice 3 (lower)",
    "Voice 4 (higher)",
    "Voice 5 (lower)",
    "Voice 6 (higher)",
    "Voice 7 (lower)",
    "Voice 8 (higher)",
];

#[derive(Default)]
pub struct VoiceState {
    worker: Mutex<Option<mpsc::Sender<Cmd>>>,
    pub listening: AtomicBool,
    pub speaking: AtomicBool,
    /// Whether the reply being produced is spoken.
    pub speak_turn: AtomicBool,
    pub sentence_buffer: Mutex<String>,
    pub last_error: Mutex<Option<String>>,
    installing: AtomicBool,
}

pub struct ModelPaths {
    pub stt_encoder: String,
    pub stt_decoder: String,
    pub stt_tokens: String,
    pub tts_model: String,
    pub tts_voices: String,
    pub tts_tokens: String,
    pub tts_lexicon: String,
}

pub fn paths(core: &Core) -> ModelPaths {
    let dir = core.profile.models_dir();
    let p = |parts: &[&str]| -> String {
        let mut path = dir.clone();
        for part in parts {
            path.push(part);
        }
        path.to_string_lossy().to_string()
    };
    ModelPaths {
        stt_encoder: p(&[STT_DIR, "encoder_model.ort"]),
        stt_decoder: p(&[STT_DIR, "decoder_model_merged.ort"]),
        stt_tokens: p(&[STT_DIR, "tokens.txt"]),
        tts_model: p(&[TTS_DIR, "model.fp16.onnx"]),
        tts_voices: p(&[TTS_DIR, "voices.bin"]),
        tts_tokens: p(&[TTS_DIR, "tokens.txt"]),
        tts_lexicon: p(&[LEXICON]),
    }
}

fn all_exist(files: &[&String]) -> bool {
    files.iter().all(|f| Path::new(f.as_str()).is_file())
}

pub fn stt_installed(core: &Core) -> bool {
    let m = paths(core);
    all_exist(&[&m.stt_encoder, &m.stt_decoder, &m.stt_tokens])
}

pub fn tts_installed(core: &Core) -> bool {
    let m = paths(core);
    all_exist(&[&m.tts_model, &m.tts_voices, &m.tts_tokens, &m.tts_lexicon])
}

fn send(core: &Arc<Core>, command: Cmd) {
    let mut worker = core.voice.worker.lock().unwrap();
    let sender = worker.get_or_insert_with(|| engine::spawn(core.clone()));
    if sender.send(command).is_err() {
        *worker = None;
    }
}

pub fn latest_thread(core: &Core) -> Option<String> {
    core.db()
        .query_row(
            "SELECT id FROM threads ORDER BY updated_at DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()
        .ok()
        .flatten()
}

fn voice_setting(core: &Core) -> Value {
    settings::get(core, "voice").unwrap_or(Value::Null)
}

fn speech_params(setting: &Value) -> (i32, f32) {
    (
        setting["voice"].as_i64().unwrap_or(1).clamp(0, 7) as i32,
        setting["speed"].as_f64().unwrap_or(1.0).clamp(0.6, 1.6) as f32,
    )
}

/// Removes what should not be read aloud and what the speech model cannot say.
pub fn speakable(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '*' | '_' | '#' | '`' | '~' | '|' => {}
            '\n' | '\r' | '\t' => out.push(' '),
            c if c.is_ascii() || c.is_alphanumeric() => out.push(c),
            '\u{2019}' | '\u{2018}' => out.push('\''),
            '\u{2014}' | '\u{2013}' => out.push_str(", "),
            '\u{2026}' => out.push_str("..."),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Splits complete sentences off the front of `buffer`, leaving the unfinished rest.
pub fn take_sentences(buffer: &mut String) -> Vec<String> {
    let mut sentences = Vec::new();
    loop {
        let chars: Vec<(usize, char)> = buffer.char_indices().collect();
        let mut cut = None;
        for (i, (at, c)) in chars.iter().enumerate() {
            let boundary = matches!(c, '.' | '!' | '?' | '\n')
                && chars
                    .get(i + 1)
                    .is_some_and(|(_, next)| next.is_whitespace());
            // Very short fragments ("Hm.") are held and spoken with what follows.
            if boundary && *at >= 12 {
                cut = Some(at + c.len_utf8());
                break;
            }
        }
        let Some(cut) = cut else { break };
        let sentence = speakable(&buffer[..cut]);
        *buffer = buffer[cut..].trim_start().to_string();
        if !sentence.is_empty() {
            sentences.push(sentence);
        }
    }
    sentences
}

// ---- hooks called by the conversation and the agent ---------------------------------

/// Decides, when the user says something, whether the reply to it will be spoken.
pub fn on_user_message(core: &Arc<Core>, modality: Option<&str>) {
    let setting = voice_setting(core);
    let mode = setting["speak"].as_str().unwrap_or("voice");
    let speak = setting["output_enabled"].as_bool().unwrap_or(true)
        && (mode == "always" || (mode == "voice" && modality == Some("voice")))
        && tts_installed(core);
    core.voice.sentence_buffer.lock().unwrap().clear();
    core.voice.speak_turn.store(speak, Ordering::SeqCst);
}

pub fn on_reply_text(core: &Arc<Core>, text: &str) {
    if !core.voice.speak_turn.load(Ordering::SeqCst) {
        return;
    }
    let sentences = {
        let mut buffer = core.voice.sentence_buffer.lock().unwrap();
        buffer.push_str(text);
        take_sentences(&mut buffer)
    };
    let (sid, speed) = speech_params(&voice_setting(core));
    for text in sentences {
        send(core, Cmd::Speak { text, sid, speed });
    }
}

/// Speaks what is left of the reply. Returns whether speech is playing or about to, in
/// which case the speech worker ends the speaking state when the audio is done.
pub fn on_reply_end(core: &Arc<Core>) -> bool {
    if !core.voice.speak_turn.swap(false, Ordering::SeqCst) {
        return core.voice.speaking.load(Ordering::SeqCst);
    }
    let rest = speakable(&std::mem::take(
        &mut *core.voice.sentence_buffer.lock().unwrap(),
    ));
    if !rest.is_empty() {
        let (sid, speed) = speech_params(&voice_setting(core));
        send(
            core,
            Cmd::Speak {
                text: rest,
                sid,
                speed,
            },
        );
        return true;
    }
    core.voice.speaking.load(Ordering::SeqCst)
}

// ---- model installation --------------------------------------------------------------

struct Download {
    url: String,
    /// Final file or directory that proves this item is installed.
    proof: PathBuf,
    archive: bool,
    label: &'static str,
}

fn downloads(core: &Core) -> Vec<Download> {
    let dir = core.profile.models_dir();
    vec![
        Download {
            url: format!("{RELEASES}/asr-models/{STT_DIR}.tar.bz2"),
            proof: dir.join(STT_DIR).join("encoder_model.ort"),
            archive: true,
            label: "speech recognition model",
        },
        Download {
            url: format!("{RELEASES}/tts-models/{TTS_DIR}.tar.bz2"),
            proof: dir.join(TTS_DIR).join("model.fp16.onnx"),
            archive: true,
            label: "speech model",
        },
        Download {
            url: format!("{RELEASES}/tts-models/{LEXICON}"),
            proof: dir.join(LEXICON),
            archive: false,
            label: "pronunciation lexicon",
        },
    ]
}

async fn fetch(
    core: &Core,
    job: &jobs::Job,
    item: &Download,
    index: usize,
    count: usize,
) -> Result<(), String> {
    use std::io::Write;
    let dir = core.profile.models_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = item.url.rsplit('/').next().unwrap_or("download");
    let part = dir.join(format!("{name}.part"));
    let response = reqwest::Client::new()
        .get(&item.url)
        .send()
        .await
        .map_err(|_| format!("The {} could not be downloaded: no connection.", item.label))?;
    if !response.status().is_success() {
        return Err(format!(
            "The {} could not be downloaded ({}).",
            item.label,
            response.status()
        ));
    }
    let total = response.content_length();
    let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    let mut stream = response.bytes_stream();
    let mut received: u64 = 0;
    let mut last_report = std::time::Instant::now();
    while let Some(chunk) = stream.next().await {
        if job.cancel.is_cancelled() {
            drop(file);
            let _ = std::fs::remove_file(&part);
            return Err("cancelled".into());
        }
        let chunk =
            chunk.map_err(|_| format!("The download of the {} was interrupted.", item.label))?;
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        received += chunk.len() as u64;
        if last_report.elapsed().as_millis() > 400 {
            last_report = std::time::Instant::now();
            let fraction = total.map(|t| received as f64 / t as f64).unwrap_or(0.0);
            jobs::progress(
                core,
                &job.id,
                Some((index as f64 + fraction) / count as f64),
                &format!(
                    "Downloading the {} ({} MB)",
                    item.label,
                    received / 1_000_000
                ),
            );
        }
    }
    drop(file);
    if item.archive {
        jobs::progress(
            core,
            &job.id,
            Some((index as f64 + 1.0) / count as f64),
            &format!("Unpacking the {}", item.label),
        );
        let (archive, target) = (part.clone(), dir.clone());
        tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
            let file = std::fs::File::open(&archive).map_err(|e| e.to_string())?;
            tar::Archive::new(bzip2::read::BzDecoder::new(file))
                .unpack(&target)
                .map_err(|e| format!("The archive could not be unpacked: {e}"))
        })
        .await
        .map_err(|e| e.to_string())??;
        let _ = std::fs::remove_file(&part);
    } else {
        std::fs::rename(&part, &item.proof).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn op_install(core: &Arc<Core>, _input: Value) -> OpResult {
    if core.voice.installing.swap(true, Ordering::SeqCst) {
        return Err(OpError::conflict(
            "The speech models are already being installed.",
        ));
    }
    let job = jobs::start(
        core,
        "voice.install",
        "Install local speech models",
        Some("C04"),
    );
    let core2 = core.clone();
    let job_id = job.id.clone();
    tauri::async_runtime::spawn(async move {
        let items: Vec<Download> = downloads(&core2)
            .into_iter()
            .filter(|d| !d.proof.exists())
            .collect();
        let count = items.len().max(1);
        let mut outcome = Ok(());
        for (index, item) in items.iter().enumerate() {
            outcome = fetch(&core2, &job, item, index, count).await;
            if outcome.is_err() {
                break;
            }
        }
        match outcome {
            Ok(()) => jobs::finish(&core2, &job.id, "completed", "Speech models are installed."),
            Err(e) if e == "cancelled" => jobs::finish(
                &core2,
                &job.id,
                "cancelled",
                "Cancelled. Models that were already unpacked stay installed.",
            ),
            Err(e) => jobs::finish(&core2, &job.id, "failed", &e),
        }
        core2.voice.installing.store(false, Ordering::SeqCst);
        core2.emit("voice.changed", json!({}));
    });
    core.emit("voice.changed", json!({}));
    Ok(json!({ "job_id": job_id }))
}

// ---- operations ----------------------------------------------------------------------

fn device_names() -> (Option<String>, Option<String>) {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    let name = |d: Option<cpal::Device>| {
        d.and_then(|d| d.description().ok().map(|desc| desc.name().to_string()))
    };
    (
        name(host.default_input_device()),
        name(host.default_output_device()),
    )
}

fn op_status(core: &Arc<Core>, _input: Value) -> OpResult {
    let (input_device, output_device) = device_names();
    Ok(json!({
        "stt_installed": stt_installed(core),
        "tts_installed": tts_installed(core),
        "installing": core.voice.installing.load(Ordering::SeqCst),
        "listening": core.voice.listening.load(Ordering::SeqCst),
        "speaking": core.voice.speaking.load(Ordering::SeqCst),
        "input_device": input_device,
        "output_device": output_device,
        "voices": VOICES,
        "error": core.voice.last_error.lock().unwrap().clone(),
        "models_dir": core.profile.models_dir().to_string_lossy(),
        "download_size_mb": 110,
    }))
}

#[derive(Deserialize)]
struct ListenInput {
    thread_id: Option<String>,
}

#[derive(Deserialize)]
struct StopInput {
    #[serde(default)]
    discard: bool,
}

#[derive(Deserialize)]
struct SayInput {
    text: String,
    voice: Option<i32>,
    speed: Option<f32>,
}

fn op_listen_start(core: &Arc<Core>, input: Value) -> OpResult {
    let input: ListenInput = parse(input)?;
    let setting = voice_setting(core);
    if !setting["input_enabled"].as_bool().unwrap_or(true) {
        return Err(OpError::new(
            "voice_unavailable",
            "Voice input is turned off.",
        ));
    }
    if !stt_installed(core) {
        return Err(OpError::new(
            "voice_unavailable",
            "The speech recognition model is not installed.",
        ));
    }
    *core.voice.last_error.lock().unwrap() = None;
    send(
        core,
        Cmd::Listen {
            thread_id: input.thread_id,
        },
    );
    Ok(json!({ "listening": true }))
}

fn op_listen_stop(core: &Arc<Core>, input: Value) -> OpResult {
    let input: StopInput = parse(if input.is_null() { json!({}) } else { input })?;
    send(
        core,
        Cmd::StopListen {
            discard: input.discard,
        },
    );
    Ok(json!({ "listening": false }))
}

/// Stops the speech that is playing and nothing else: the reply text, the conversation
/// and any other work continue.
fn op_stop_speaking(core: &Arc<Core>, _input: Value) -> OpResult {
    send(core, Cmd::StopSpeak);
    Ok(json!({ "speaking": false }))
}

/// Speaks a text now; used for the voice preview. Nothing is stored.
fn op_say(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SayInput = parse(input)?;
    if !tts_installed(core) {
        return Err(OpError::new(
            "voice_unavailable",
            "The speech model is not installed.",
        ));
    }
    let (sid, speed) = speech_params(&voice_setting(core));
    let text = speakable(&input.text);
    if text.is_empty() {
        return Err(OpError::invalid("There is nothing to say"));
    }
    *core.voice.last_error.lock().unwrap() = None;
    send(core, Cmd::StopSpeak);
    send(
        core,
        Cmd::Speak {
            text,
            sid: input.voice.unwrap_or(sid).clamp(0, 7),
            speed: input.speed.unwrap_or(speed).clamp(0.6, 1.6),
        },
    );
    Ok(json!({ "speaking": true }))
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "voice.status",
            "Speech engines, devices and current activity",
            Risk::Read,
            op_status,
        ),
        OpDef::new(
            "voice.install",
            "Download the local speech models",
            Risk::Write,
            op_install,
        ),
        OpDef::new(
            "voice.listen_start",
            "Start listening to the microphone",
            Risk::Write,
            op_listen_start,
        ),
        OpDef::new(
            "voice.listen_stop",
            "Stop listening and send what was said",
            Risk::Write,
            op_listen_stop,
        ),
        OpDef::new(
            "voice.stop_speaking",
            "Stop the speech that is playing",
            Risk::Write,
            op_stop_speaking,
        ),
        OpDef::new("voice.say", "Speak a text now", Risk::Write, op_say),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::execute;

    #[test]
    fn sentences_are_cut_at_boundaries_and_the_rest_is_kept() {
        let mut buffer = String::from("Good morning to you. It is rai");
        assert_eq!(take_sentences(&mut buffer), vec!["Good morning to you."]);
        assert_eq!(buffer, "It is rai");
        buffer.push_str("ning today! Stay");
        assert_eq!(take_sentences(&mut buffer), vec!["It is raining today!"]);
        assert_eq!(buffer, "Stay");
    }

    #[test]
    fn short_fragments_wait_for_more_text() {
        let mut buffer = String::from("Hm. That is a good question. ");
        assert_eq!(
            take_sentences(&mut buffer),
            vec!["Hm. That is a good question."]
        );
    }

    #[test]
    fn markup_and_symbols_are_not_read_aloud() {
        assert_eq!(
            speakable("**Sure** \u{2014} it\u{2019}s `done` \u{1F600}\nok"),
            "Sure , it's done ok"
        );
    }

    #[test]
    fn without_models_voice_is_unavailable_and_text_is_unaffected() {
        let (core, _, _dir) = core();
        let status = execute(&core, "voice.status", Value::Null).unwrap();
        assert_eq!(status["stt_installed"], false);
        let err = execute(&core, "voice.listen_start", json!({})).unwrap_err();
        assert_eq!(err.code, "voice_unavailable");
        assert_eq!(
            execute(&core, "voice.say", json!({ "text": "hi" }))
                .unwrap_err()
                .code,
            "voice_unavailable"
        );
        // A reply is not marked for speech when there is no speech model.
        on_user_message(&core, Some("voice"));
        assert!(!core.voice.speak_turn.load(Ordering::SeqCst));
    }
}

/// Checks the installed speech models against each other: a sentence is synthesized and
/// then recognized. Needs the models; run with
/// `FRANZISKA_MODELS_DIR=<profile>/models cargo test speech_round_trip -- --ignored`.
#[cfg(test)]
mod live {
    use sherpa_onnx::*;

    #[test]
    #[ignore]
    fn speech_round_trip() {
        let dir = std::path::PathBuf::from(
            std::env::var("FRANZISKA_MODELS_DIR").expect("FRANZISKA_MODELS_DIR"),
        );
        let p = |parts: &[&str]| {
            let mut path = dir.clone();
            parts.iter().for_each(|x| path.push(x));
            Some(path.to_string_lossy().to_string())
        };
        let tts = OfflineTts::create(&OfflineTtsConfig {
            model: OfflineTtsModelConfig {
                kitten: OfflineTtsKittenModelConfig {
                    model: p(&[super::TTS_DIR, "model.fp16.onnx"]),
                    voices: p(&[super::TTS_DIR, "voices.bin"]),
                    tokens: p(&[super::TTS_DIR, "tokens.txt"]),
                    lexicon: p(&[super::LEXICON]),
                    length_scale: 1.0,
                    ..Default::default()
                },
                num_threads: 2,
                ..Default::default()
            },
            ..Default::default()
        })
        .expect("speech model");
        let config = GenerationConfig {
            sid: 1,
            speed: 1.0,
            ..Default::default()
        };
        let started = std::time::Instant::now();
        let audio = tts
            .generate_with_config(
                "Hello there. The weather is nice today.",
                &config,
                None::<fn(&[f32], f32) -> bool>,
            )
            .expect("speech");
        let seconds = audio.samples().len() as f32 / audio.sample_rate() as f32;
        println!(
            "synthesized {seconds:.2}s of audio in {:.2}s",
            started.elapsed().as_secs_f32()
        );
        let samples = LinearResampler::create(audio.sample_rate(), 16000)
            .unwrap()
            .resample(audio.samples(), true);

        let mut rc = OfflineRecognizerConfig::default();
        rc.model_config.moonshine.encoder = p(&[super::STT_DIR, "encoder_model.ort"]);
        rc.model_config.moonshine.merged_decoder = p(&[super::STT_DIR, "decoder_model_merged.ort"]);
        rc.model_config.tokens = p(&[super::STT_DIR, "tokens.txt"]);
        rc.model_config.num_threads = 2;
        let recognizer = OfflineRecognizer::create(&rc).expect("recognition model");
        let stream = recognizer.create_stream();
        let started = std::time::Instant::now();
        stream.accept_waveform(16000, &samples);
        recognizer.decode(&stream);
        let text = stream.get_result().unwrap().text.to_lowercase();
        println!(
            "recognized in {:.2}s: {text}",
            started.elapsed().as_secs_f32()
        );
        assert!(text.contains("hello") && text.contains("weather"), "{text}");
    }
}
