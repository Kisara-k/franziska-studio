//! Local text embeddings: the one boundary to the embedding model. Retrieval works without
//! it (keyword search); with it, search also finds what was meant in other words.
//!
//! The model runs in ONNX Runtime loaded from a DLL in the profile, not linked into the
//! binary: the speech library already links its own static copy, and two static copies
//! cannot share one executable.

use crate::core::Core;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Stored with every vector. A vector made by another model is ignored and made again.
pub const MODEL_ID: &str = "multilingual-e5-small-q8";
#[cfg(test)]
pub const DIMENSIONS: usize = 384;

/// What a profile needs for local embeddings, with where each file comes from.
pub const MODEL_FILES: &[(&str, &str)] = &[
    (
        "model_quantized.onnx",
        "https://huggingface.co/Xenova/multilingual-e5-small/resolve/main/onnx/model_quantized.onnx",
    ),
    (
        "tokenizer.json",
        "https://huggingface.co/Xenova/multilingual-e5-small/resolve/main/tokenizer.json",
    ),
    (
        "config.json",
        "https://huggingface.co/Xenova/multilingual-e5-small/resolve/main/config.json",
    ),
    (
        "special_tokens_map.json",
        "https://huggingface.co/Xenova/multilingual-e5-small/resolve/main/special_tokens_map.json",
    ),
    (
        "tokenizer_config.json",
        "https://huggingface.co/Xenova/multilingual-e5-small/resolve/main/tokenizer_config.json",
    ),
];

/// ONNX Runtime 1.24.4 for Windows x64, from Microsoft's package on PyPI (a zip archive).
pub const RUNTIME_ARCHIVE: &str = "https://files.pythonhosted.org/packages/05/fb/a592736d968c2f58e12de4d52088dda8e0e724b26ad5c0487263adb45875/onnxruntime-1.24.4-cp313-cp313-win_amd64.whl";
pub const RUNTIME_MEMBER: &str = "onnxruntime/capi/onnxruntime.dll";
pub const RUNTIME_FILE: &str = "onnxruntime.dll";

pub trait Embedder: Send + Sync {
    fn id(&self) -> &str;
    /// One unit-length vector per text. `query` marks a search query as opposed to stored
    /// text; this model was trained with a different prefix for each.
    fn embed(&self, texts: &[String], query: bool) -> Result<Vec<Vec<f32>>, String>;
    /// Cosine similarity that counts as related, the higher bar for a confident match, and
    /// how far below the best match another one may score and still count.
    /// These depend on the model: each spreads its scores differently.
    fn thresholds(&self) -> (f32, f32, f32);
}

pub fn dir(core: &Core) -> PathBuf {
    core.profile.models_dir().join("embedding")
}

pub fn installed(dir: &Path) -> bool {
    dir.join(RUNTIME_FILE).is_file() && MODEL_FILES.iter().all(|(name, _)| dir.join(name).is_file())
}

/// Size of the whole download, for the interface.
pub const DOWNLOAD_MB: u32 = 150;

/// Downloads one file to `target`, reporting progress on the job. A partial file never
/// takes the final name.
async fn download(
    core: &Core,
    job: &crate::jobs::Job,
    url: &str,
    target: &Path,
    step: (usize, usize),
) -> Result<(), String> {
    use futures_util::StreamExt;
    use std::io::Write;
    let name = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file");
    let part = target.with_extension("part");
    let response = reqwest::Client::new()
        .get(url)
        .send()
        .await
        .map_err(|_| format!("{name} could not be downloaded: no connection."))?;
    if !response.status().is_success() {
        return Err(format!(
            "{name} could not be downloaded ({}).",
            response.status()
        ));
    }
    let total = response.content_length();
    let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    let mut stream = response.bytes_stream();
    let (mut received, mut last_report) = (0u64, std::time::Instant::now());
    while let Some(chunk) = stream.next().await {
        if job.cancel.is_cancelled() {
            drop(file);
            let _ = std::fs::remove_file(&part);
            return Err("cancelled".into());
        }
        let chunk = chunk.map_err(|_| format!("The download of {name} was interrupted."))?;
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        received += chunk.len() as u64;
        if last_report.elapsed().as_millis() > 400 {
            last_report = std::time::Instant::now();
            let fraction = total.map_or(0.0, |t| received as f64 / t as f64);
            crate::jobs::progress(
                core,
                &job.id,
                Some((step.0 as f64 + fraction) / step.1 as f64),
                &format!("Downloading {name}"),
            );
        }
    }
    drop(file);
    std::fs::rename(&part, target).map_err(|e| e.to_string())
}

async fn install(core: &Arc<Core>, job: &crate::jobs::Job) -> Result<(), String> {
    let dir = dir(core);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let steps = MODEL_FILES.len() + 1;
    for (index, (name, url)) in MODEL_FILES.iter().enumerate() {
        if !dir.join(name).is_file() {
            download(core, job, url, &dir.join(name), (index, steps)).await?;
        }
    }
    if !dir.join(RUNTIME_FILE).is_file() {
        let archive = dir.join("onnxruntime.zip");
        download(core, job, RUNTIME_ARCHIVE, &archive, (steps - 1, steps)).await?;
        let (from, to) = (archive.clone(), dir.join(RUNTIME_FILE));
        tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
            let file = std::fs::File::open(&from).map_err(|e| e.to_string())?;
            let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
            let mut member = zip
                .by_name(RUNTIME_MEMBER)
                .map_err(|e| format!("The runtime archive is not as expected: {e}"))?;
            let part = to.with_extension("part");
            let mut out = std::fs::File::create(&part).map_err(|e| e.to_string())?;
            std::io::copy(&mut member, &mut out).map_err(|e| e.to_string())?;
            drop(out);
            std::fs::rename(&part, &to).map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??;
        let _ = std::fs::remove_file(&archive);
    }
    Ok(())
}

/// Starts the download as a background job. Afterwards the vectors for what is already
/// stored are made, so search by meaning works at once.
pub fn op_install(core: &Arc<Core>, _input: serde_json::Value) -> crate::core::OpResult {
    use std::sync::atomic::Ordering;
    if installed(&dir(core)) {
        return Ok(serde_json::json!({ "installed": true }));
    }
    if core.embed_installing.swap(true, Ordering::SeqCst) {
        return Err(crate::core::OpError::conflict(
            "The search model is already being installed.",
        ));
    }
    let job = crate::jobs::start(
        core,
        "memory.install",
        "Install the search model",
        Some("C11"),
    );
    let core = core.clone();
    tauri::async_runtime::spawn(async move {
        let outcome = install(&core, &job).await;
        core.embed_installing.store(false, Ordering::SeqCst);
        match outcome {
            Ok(()) => {
                crate::jobs::progress(&core, &job.id, None, "Indexing what is already stored");
                let indexer = core.clone();
                let made = tauri::async_runtime::spawn_blocking(move || {
                    crate::recall::index_pending(&indexer)
                })
                .await
                .unwrap_or(0);
                let detail = if get(&core).is_some() {
                    format!("The search model is installed. {made} items were indexed.")
                } else {
                    "The files are installed, but the model could not be loaded.".to_string()
                };
                let status = if get(&core).is_some() {
                    "completed"
                } else {
                    "failed"
                };
                crate::jobs::finish(&core, &job.id, status, &detail);
            }
            Err(e) if e == "cancelled" => {
                crate::jobs::finish(&core, &job.id, "cancelled", "The download was cancelled.")
            }
            Err(e) => crate::jobs::finish(&core, &job.id, "failed", &e),
        }
        core.emit("memory.learning", serde_json::json!({}));
    });
    Ok(serde_json::json!({ "started": true }))
}

pub struct LocalEmbedder {
    model: Mutex<fastembed::TextEmbedding>,
}

impl LocalEmbedder {
    pub fn load(dir: &Path) -> Result<Self, String> {
        use fastembed::{
            InitOptionsUserDefined, Pooling, TextEmbedding, TokenizerFiles,
            UserDefinedEmbeddingModel,
        };
        if !installed(dir) {
            return Err("The embedding model is not installed.".into());
        }
        // ONNX Runtime reads this once, when the first session is created. It is set before
        // any other thread can be using the embedder, which is created under a lock.
        unsafe { std::env::set_var("ORT_DYLIB_PATH", dir.join(RUNTIME_FILE)) };
        let read = |name: &str| std::fs::read(dir.join(name)).map_err(|e| format!("{name}: {e}"));
        let model = UserDefinedEmbeddingModel::new(
            read("model_quantized.onnx")?,
            TokenizerFiles {
                tokenizer_file: read("tokenizer.json")?,
                config_file: read("config.json")?,
                special_tokens_map_file: read("special_tokens_map.json")?,
                tokenizer_config_file: read("tokenizer_config.json")?,
            },
        )
        .with_pooling(Pooling::Mean);
        // Two threads: enough for short texts, and it leaves the machine responsive.
        let options = InitOptionsUserDefined::new().with_intra_threads(2);
        let model =
            TextEmbedding::try_new_from_user_defined(model, options).map_err(|e| e.to_string())?;
        Ok(LocalEmbedder {
            model: Mutex::new(model),
        })
    }
}

impl Embedder for LocalEmbedder {
    fn id(&self) -> &str {
        MODEL_ID
    }

    fn embed(&self, texts: &[String], query: bool) -> Result<Vec<Vec<f32>>, String> {
        let prefix = if query { "query: " } else { "passage: " };
        let prefixed: Vec<String> = texts.iter().map(|t| format!("{prefix}{t}")).collect();
        let mut vectors = self
            .model
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .embed(prefixed, Some(16))
            .map_err(|e| e.to_string())?;
        for v in &mut vectors {
            normalize(v);
        }
        Ok(vectors)
    }

    /// Measured with this model on short texts: related pairs score about 0.80 to 0.82,
    /// unrelated ones 0.72 to 0.76.
    fn thresholds(&self) -> (f32, f32, f32) {
        (0.79, 0.84, 0.03)
    }
}

pub fn normalize(v: &mut [f32]) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 0.0 {
        v.iter_mut().for_each(|x| *x /= norm);
    }
}

/// Cosine similarity of two unit-length vectors.
pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub fn to_blob(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

pub fn from_blob(bytes: &[u8]) -> Vec<f32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect()
}

/// The embedder for this profile, loaded on first use. `None` when the model is not
/// installed or cannot be loaded; callers then fall back to keyword search.
pub fn get(core: &Core) -> Option<Arc<dyn Embedder>> {
    let mut slot = core.embedder.lock().unwrap_or_else(|p| p.into_inner());
    if slot.is_none() && installed(&dir(core)) {
        match LocalEmbedder::load(&dir(core)) {
            Ok(embedder) => *slot = Some(Arc::new(embedder)),
            Err(e) => eprintln!("embeddings: {e}"),
        }
    }
    slot.clone()
}

#[cfg(test)]
pub mod testing {
    use super::*;

    /// A stand-in with no model: each known word is one dimension, so texts that share
    /// words are similar. Synonym pairs share a dimension, which is what a real model adds.
    pub struct FakeEmbedder;

    const SYNONYMS: &[(&str, &str)] = &[
        ("automobile", "car"),
        ("physician", "doctor"),
        ("feline", "cat"),
    ];

    impl Embedder for FakeEmbedder {
        fn id(&self) -> &str {
            "fake"
        }
        fn thresholds(&self) -> (f32, f32, f32) {
            (0.3, 0.6, 1.0)
        }
        fn embed(&self, texts: &[String], _query: bool) -> Result<Vec<Vec<f32>>, String> {
            Ok(texts
                .iter()
                .map(|text| {
                    let mut v = vec![0.0f32; 64];
                    for word in text.to_lowercase().split(|c: char| !c.is_alphanumeric()) {
                        if word.len() < 3 {
                            continue;
                        }
                        let word = SYNONYMS
                            .iter()
                            .find(|(a, _)| *a == word)
                            .map_or(word, |(_, b)| b);
                        let slot = word
                            .bytes()
                            .fold(7usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize))
                            % 64;
                        v[slot] += 1.0;
                    }
                    normalize(&mut v);
                    v
                })
                .collect())
        }
    }

    pub fn install_fake(core: &Core) {
        *core.embedder.lock().unwrap() = Some(Arc::new(FakeEmbedder));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors_survive_storage() {
        let v = vec![0.25f32, -1.5, 3.0];
        assert_eq!(from_blob(&to_blob(&v)), v);
    }

    /// The real model, linked beside the speech library. Run with
    /// `FRANZISKA_MODELS_DIR=<profile>/models cargo test embedding_round_trip -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn embedding_round_trip() {
        let dir =
            PathBuf::from(std::env::var("FRANZISKA_MODELS_DIR").expect("FRANZISKA_MODELS_DIR"))
                .join("embedding");
        let started = std::time::Instant::now();
        let embedder = LocalEmbedder::load(&dir).unwrap();
        let load_ms = started.elapsed().as_millis();
        let texts: Vec<String> = [
            "The user works as a nurse on night shifts",
            "The user's cat is called Miso",
            "Der Benutzer lernt Italienisch",
        ]
        .map(String::from)
        .to_vec();
        let started = std::time::Instant::now();
        let stored = embedder.embed(&texts, false).unwrap();
        let embed_ms = started.elapsed().as_millis();
        let started = std::time::Instant::now();
        let query = embedder
            .embed(&["what is my job at the hospital?".to_string()], true)
            .unwrap();
        let query_ms = started.elapsed().as_millis();
        let scores: Vec<f32> = stored.iter().map(|v| dot(&query[0], v)).collect();
        println!(
            "load {load_ms} ms, 3 texts {embed_ms} ms, 1 query {query_ms} ms, scores {scores:?}"
        );
        assert_eq!(stored[0].len(), DIMENSIONS);
        assert!(scores[0] > scores[1] && scores[0] > scores[2], "{scores:?}");
        let italian = embedder
            .embed(&["which language am I studying?".to_string()], true)
            .unwrap();
        let scores: Vec<f32> = stored.iter().map(|v| dot(&italian[0], v)).collect();
        println!("cross-language scores {scores:?}");
        assert!(scores[2] > scores[0] && scores[2] > scores[1], "{scores:?}");
    }
}
