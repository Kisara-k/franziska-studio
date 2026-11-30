//! The speech worker: one thread that owns the microphone, the speaker and the local
//! speech models. Commands come in over a channel; everything it does is reported as events.

use super::{ModelPaths, paths};
use crate::core::Core;
use crate::{ops, presentation};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde_json::json;
use sherpa_onnx::{
    GenerationConfig, LinearResampler, OfflineRecognizer, OfflineRecognizerConfig, OfflineTts,
    OfflineTtsConfig, OfflineTtsKittenModelConfig, OfflineTtsModelConfig,
};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub enum Cmd {
    Listen { thread_id: Option<String> },
    StopListen { discard: bool },
    Speak { text: String, sid: i32, speed: f32 },
    StopSpeak,
}

/// Loudness above which a 50 ms window counts as speech.
const SPEECH_RMS: f32 = 0.012;
/// Silence after speech that ends an utterance.
const END_SILENCE: Duration = Duration::from_millis(1300);
/// Give up when nothing was said at all.
const NO_SPEECH: Duration = Duration::from_secs(8);
const MAX_UTTERANCE: Duration = Duration::from_secs(45);
/// The worker wakes this often while it has audio to move; it sleeps otherwise.
const TICK: Duration = Duration::from_millis(40);
const OUTPUT_IDLE_CLOSE: Duration = Duration::from_secs(10);

struct Capture {
    _stream: cpal::Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    rate: u32,
    started: Instant,
    thread_id: Option<String>,
    heard_speech: bool,
    silence_since: Option<Instant>,
    checked: usize,
    auto_stop: bool,
}

struct Output {
    _stream: cpal::Stream,
    buffer: Arc<Mutex<VecDeque<f32>>>,
    rate: u32,
    level: Arc<AtomicU32>,
    idle_since: Option<Instant>,
}

struct Engine {
    core: Arc<Core>,
    recognizer: Option<OfflineRecognizer>,
    tts: Option<OfflineTts>,
    capture: Option<Capture>,
    output: Option<Output>,
    queue: VecDeque<(String, i32, f32)>,
    speaking: bool,
}

pub fn spawn(core: Arc<Core>) -> mpsc::Sender<Cmd> {
    let (tx, rx) = mpsc::channel::<Cmd>();
    std::thread::Builder::new()
        .name("voice".into())
        .spawn(move || {
            let mut engine = Engine {
                core,
                recognizer: None,
                tts: None,
                capture: None,
                output: None,
                queue: VecDeque::new(),
                speaking: false,
            };
            loop {
                let command = if engine.busy() {
                    match rx.recv_timeout(TICK) {
                        Ok(c) => Some(c),
                        Err(RecvTimeoutError::Timeout) => None,
                        Err(RecvTimeoutError::Disconnected) => break,
                    }
                } else {
                    // Nothing to move: wait without waking.
                    match rx.recv() {
                        Ok(c) => Some(c),
                        Err(_) => break,
                    }
                };
                if let Some(command) = command {
                    engine.handle(command);
                }
                engine.tick();
            }
        })
        .expect("voice thread");
    tx
}

fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

impl Engine {
    fn busy(&self) -> bool {
        self.capture.is_some() || self.speaking || !self.queue.is_empty() || self.output.is_some()
    }

    fn fail(&self, message: impl Into<String>) {
        let message = message.into();
        *self.core.voice.last_error.lock().unwrap() = Some(message.clone());
        self.core.emit("voice.error", json!({ "message": message }));
    }

    fn handle(&mut self, command: Cmd) {
        match command {
            Cmd::Listen { thread_id } => {
                // Starting to talk interrupts the spoken reply, and only that.
                self.stop_speaking();
                if self.capture.is_none() {
                    match self.start_capture(thread_id) {
                        Ok(capture) => {
                            self.capture = Some(capture);
                            self.core.voice.listening.store(true, Ordering::SeqCst);
                            presentation::set(&self.core, Some("listening"), None);
                            self.core.emit("voice.changed", json!({}));
                        }
                        Err(e) => self.fail(e),
                    }
                }
            }
            Cmd::StopListen { discard } => self.finish_capture(discard),
            Cmd::Speak { text, sid, speed } => self.queue.push_back((text, sid, speed)),
            Cmd::StopSpeak => self.stop_speaking(),
        }
    }

    fn stop_speaking(&mut self) {
        self.queue.clear();
        if let Some(output) = &self.output {
            output.buffer.lock().unwrap().clear();
        }
        self.core.voice.sentence_buffer.lock().unwrap().clear();
        self.core.voice.speak_turn.store(false, Ordering::SeqCst);
    }

    fn start_capture(&self, thread_id: Option<String>) -> Result<Capture, String> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or("No microphone was found.")?;
        let config = device
            .default_input_config()
            .map_err(|e| format!("The microphone cannot be used: {e}"))?;
        let channels = config.channels() as usize;
        let rate = config.sample_rate();
        let samples = Arc::new(Mutex::new(Vec::<f32>::with_capacity(rate as usize * 10)));
        let sink = samples.clone();
        let on_error = |e| eprintln!("microphone stream: {e}");
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_input_stream(
                config.into(),
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    let mut out = sink.lock().unwrap();
                    for frame in data.chunks(channels) {
                        out.push(frame.iter().sum::<f32>() / channels as f32);
                    }
                },
                on_error,
                None,
            ),
            cpal::SampleFormat::I16 => device.build_input_stream(
                config.into(),
                move |data: &[i16], _: &cpal::InputCallbackInfo| {
                    let mut out = sink.lock().unwrap();
                    for frame in data.chunks(channels) {
                        let sum: f32 = frame.iter().map(|s| *s as f32 / 32768.0).sum();
                        out.push(sum / channels as f32);
                    }
                },
                on_error,
                None,
            ),
            other => {
                return Err(format!(
                    "The microphone's sample format {other:?} is not supported."
                ));
            }
        }
        .map_err(|e| format!("The microphone could not be opened: {e}"))?;
        stream
            .play()
            .map_err(|e| format!("The microphone could not be started: {e}"))?;
        let auto_stop = crate::settings::get(&self.core, "voice")
            .ok()
            .and_then(|v| v["auto_stop"].as_bool())
            .unwrap_or(true);
        Ok(Capture {
            _stream: stream,
            samples,
            rate,
            started: Instant::now(),
            thread_id,
            heard_speech: false,
            silence_since: None,
            checked: 0,
            auto_stop,
        })
    }

    fn open_output(&self) -> Result<Output, String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("No audio output device was found.")?;
        let config = device
            .default_output_config()
            .map_err(|e| format!("The audio output cannot be used: {e}"))?;
        let channels = config.channels() as usize;
        let rate = config.sample_rate();
        let buffer = Arc::new(Mutex::new(VecDeque::<f32>::new()));
        let level = Arc::new(AtomicU32::new(0));
        let (source, meter) = (buffer.clone(), level.clone());
        let on_error = |e| eprintln!("output stream: {e}");
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_output_stream(
                config.into(),
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    let mut queue = source.lock().unwrap();
                    let mut energy = 0.0f32;
                    for frame in data.chunks_mut(channels) {
                        let sample = queue.pop_front().unwrap_or(0.0);
                        energy += sample * sample;
                        frame.fill(sample);
                    }
                    let frames = (data.len() / channels).max(1) as f32;
                    meter.store((energy / frames).sqrt().to_bits(), Ordering::Relaxed);
                },
                on_error,
                None,
            ),
            cpal::SampleFormat::I16 => device.build_output_stream(
                config.into(),
                move |data: &mut [i16], _: &cpal::OutputCallbackInfo| {
                    let mut queue = source.lock().unwrap();
                    let mut energy = 0.0f32;
                    for frame in data.chunks_mut(channels) {
                        let sample = queue.pop_front().unwrap_or(0.0);
                        energy += sample * sample;
                        frame.fill((sample.clamp(-1.0, 1.0) * 32767.0) as i16);
                    }
                    let frames = (data.len() / channels).max(1) as f32;
                    meter.store((energy / frames).sqrt().to_bits(), Ordering::Relaxed);
                },
                on_error,
                None,
            ),
            other => {
                return Err(format!(
                    "The output's sample format {other:?} is not supported."
                ));
            }
        }
        .map_err(|e| format!("The audio output could not be opened: {e}"))?;
        stream
            .play()
            .map_err(|e| format!("The audio output could not be started: {e}"))?;
        Ok(Output {
            _stream: stream,
            buffer,
            rate,
            level,
            idle_since: None,
        })
    }

    fn recognizer(&mut self, models: &ModelPaths) -> Result<&OfflineRecognizer, String> {
        if self.recognizer.is_none() {
            let mut config = OfflineRecognizerConfig::default();
            config.model_config.moonshine.encoder = Some(models.stt_encoder.clone());
            config.model_config.moonshine.merged_decoder = Some(models.stt_decoder.clone());
            config.model_config.tokens = Some(models.stt_tokens.clone());
            config.model_config.num_threads = 2;
            self.recognizer = Some(
                OfflineRecognizer::create(&config)
                    .ok_or("The speech recognition model could not be loaded.")?,
            );
        }
        Ok(self.recognizer.as_ref().unwrap())
    }

    fn tts(&mut self, models: &ModelPaths) -> Result<&OfflineTts, String> {
        if self.tts.is_none() {
            let config = OfflineTtsConfig {
                model: OfflineTtsModelConfig {
                    kitten: OfflineTtsKittenModelConfig {
                        model: Some(models.tts_model.clone()),
                        voices: Some(models.tts_voices.clone()),
                        tokens: Some(models.tts_tokens.clone()),
                        lexicon: Some(models.tts_lexicon.clone()),
                        length_scale: 1.0,
                        ..Default::default()
                    },
                    num_threads: 2,
                    debug: false,
                    ..Default::default()
                },
                ..Default::default()
            };
            self.tts =
                Some(OfflineTts::create(&config).ok_or("The speech model could not be loaded.")?);
        }
        Ok(self.tts.as_ref().unwrap())
    }

    fn finish_capture(&mut self, discard: bool) {
        let Some(capture) = self.capture.take() else {
            return;
        };
        let Capture {
            _stream,
            samples,
            rate,
            thread_id,
            ..
        } = capture;
        drop(_stream);
        self.core.voice.listening.store(false, Ordering::SeqCst);
        let samples = std::mem::take(&mut *samples.lock().unwrap());
        if discard || samples.is_empty() {
            presentation::set(&self.core, Some("idle"), None);
            self.core.emit("voice.changed", json!({}));
            return;
        }
        presentation::set(&self.core, Some("thinking"), None);
        self.core.emit("voice.changed", json!({}));

        let models = paths(&self.core);
        let text = (|| -> Result<String, String> {
            let audio = if rate == 16000 {
                samples
            } else {
                LinearResampler::create(rate as i32, 16000)
                    .ok_or("The recording could not be resampled.")?
                    .resample(&samples, true)
            };
            let recognizer = self.recognizer(&models)?;
            let stream = recognizer.create_stream();
            stream.accept_waveform(16000, &audio);
            recognizer.decode(&stream);
            Ok(stream
                .get_result()
                .map(|r| r.text.trim().to_string())
                .unwrap_or_default())
        })();

        match text {
            Ok(text) if !text.is_empty() => {
                self.core.emit("voice.transcript", json!({ "text": text }));
                let input = json!({ "thread_id": thread_id.or_else(|| super::latest_thread(&self.core)), "text": text, "modality": "voice" });
                if let Err(e) = ops::execute(&self.core, "conversation.send", input) {
                    presentation::set(&self.core, Some("idle"), None);
                    self.fail(e.message);
                }
            }
            Ok(_) => {
                presentation::set(&self.core, Some("idle"), None);
                self.fail("I did not catch any words.");
            }
            Err(e) => {
                presentation::set(&self.core, Some("idle"), None);
                self.fail(e);
            }
        }
    }

    fn tick(&mut self) {
        self.tick_capture();
        self.tick_speech();
    }

    fn tick_capture(&mut self) {
        let Some(capture) = &mut self.capture else {
            return;
        };
        let window = (capture.rate as usize / 20).max(1);
        let mut level = None;
        {
            let samples = capture.samples.lock().unwrap();
            while capture.checked + window <= samples.len() {
                let loud = rms(&samples[capture.checked..capture.checked + window]);
                capture.checked += window;
                level = Some(loud);
                if loud > SPEECH_RMS {
                    capture.heard_speech = true;
                    capture.silence_since = None;
                } else if capture.heard_speech && capture.silence_since.is_none() {
                    capture.silence_since = Some(Instant::now());
                }
            }
        }
        if let Some(level) = level {
            self.core
                .emit("voice.level", json!({ "source": "input", "level": level }));
        }
        let ended = capture.auto_stop
            && capture
                .silence_since
                .is_some_and(|since| since.elapsed() >= END_SILENCE);
        let nothing =
            capture.auto_stop && !capture.heard_speech && capture.started.elapsed() >= NO_SPEECH;
        let too_long = capture.started.elapsed() >= MAX_UTTERANCE;
        if nothing {
            self.finish_capture(true);
            self.fail("I did not hear anything.");
        } else if ended || too_long {
            self.finish_capture(false);
        }
    }

    fn tick_speech(&mut self) {
        // Feed the next sentence when the speaker is about to run dry.
        if !self.queue.is_empty() {
            if self.output.is_none() {
                match self.open_output() {
                    Ok(output) => self.output = Some(output),
                    Err(e) => {
                        self.queue.clear();
                        self.fail(e);
                    }
                }
            }
            let buffered = self
                .output
                .as_ref()
                .map(|o| o.buffer.lock().unwrap().len() as f32 / o.rate as f32)
                .unwrap_or(0.0);
            if self.output.is_some() && buffered < 0.25 {
                let (text, sid, speed) = self.queue.pop_front().unwrap();
                let out_rate = self.output.as_ref().unwrap().rate;
                let models = paths(&self.core);
                let audio = (|| -> Result<Vec<f32>, String> {
                    let tts = self.tts(&models)?;
                    let config = GenerationConfig {
                        sid,
                        speed,
                        ..Default::default()
                    };
                    let generated = tts
                        .generate_with_config(&text, &config, None::<fn(&[f32], f32) -> bool>)
                        .ok_or("Speech could not be generated.")?;
                    let rate = generated.sample_rate();
                    if rate as u32 == out_rate {
                        Ok(generated.samples().to_vec())
                    } else {
                        Ok(LinearResampler::create(rate, out_rate as i32)
                            .ok_or("Speech could not be resampled.")?
                            .resample(generated.samples(), true))
                    }
                })();
                match audio {
                    Ok(samples) => {
                        if let Some(output) = &mut self.output {
                            output.buffer.lock().unwrap().extend(samples);
                            output.idle_since = None;
                        }
                    }
                    Err(e) => {
                        self.queue.clear();
                        self.fail(e);
                    }
                }
            }
        }

        let playing = self
            .output
            .as_ref()
            .is_some_and(|o| !o.buffer.lock().unwrap().is_empty());
        let speaking = playing || !self.queue.is_empty();
        if speaking != self.speaking {
            self.speaking = speaking;
            self.core.voice.speaking.store(speaking, Ordering::SeqCst);
            if speaking {
                presentation::set(&self.core, Some("speaking"), None);
            } else {
                self.core
                    .emit("voice.level", json!({ "source": "output", "level": 0.0 }));
                // Speech is over; if a reply is still being produced the agent owns the state.
                if self.core.turns.lock().unwrap().is_empty() && self.capture.is_none() {
                    presentation::set(&self.core, Some("idle"), None);
                }
            }
            self.core.emit("voice.changed", json!({}));
        }
        if let Some(output) = &mut self.output {
            if playing {
                let level = f32::from_bits(output.level.load(Ordering::Relaxed));
                self.core
                    .emit("voice.level", json!({ "source": "output", "level": level }));
            } else if self.queue.is_empty() {
                // Close the device after a while so an idle application costs nothing.
                let since = *output.idle_since.get_or_insert_with(Instant::now);
                if since.elapsed() >= OUTPUT_IDLE_CLOSE {
                    self.output = None;
                }
            }
        }
    }
}
