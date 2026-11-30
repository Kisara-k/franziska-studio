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
    /// Cosine similarity that counts as related, and the higher bar for a confident match.
    /// These depend on the model: each spreads its scores differently.
    fn thresholds(&self) -> (f32, f32);
}

pub fn dir(core: &Core) -> PathBuf {
    core.profile.models_dir().join("embedding")
}

pub fn installed(dir: &Path) -> bool {
    dir.join(RUNTIME_FILE).is_file() && MODEL_FILES.iter().all(|(name, _)| dir.join(name).is_file())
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
    fn thresholds(&self) -> (f32, f32) {
        (0.79, 0.84)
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
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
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
        fn thresholds(&self) -> (f32, f32) {
            (0.3, 0.6)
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
