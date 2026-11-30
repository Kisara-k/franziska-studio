//! Recall: finding what is relevant in memory and in earlier conversations. Two signals
//! are combined by rank: keyword search (always available) and meaning vectors (when the
//! embedding model is installed). Only reading happens here; nothing is ever written to
//! memory from this module.
//!
//! What can be found is decided where the indexes are written: a private chat's messages
//! are never indexed, and only active memories are. The queries here filter again anyway.

use crate::core::{Core, OpError};
use crate::embed;
use crate::memory;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// Reciprocal rank fusion constant. 60 is the value from the original paper and the common
/// default; it keeps one list from dominating.
const RRF_K: f64 = 60.0;
/// How many candidates each signal contributes.
const CANDIDATES: usize = 24;
/// Longest text given to the embedding model, in characters.
const EMBED_CHARS: usize = 1200;

const STOPWORDS: &[&str] = &[
    "the", "and", "for", "are", "was", "were", "that", "this", "with", "from", "about", "have",
    "has", "had", "you", "your", "what", "when", "where", "which", "who", "how", "did", "does",
    "can", "could", "would", "should", "not", "but", "they", "them", "their", "there", "then",
    "than", "into", "out", "its", "our", "say", "said", "tell", "know", "remember",
];

fn words(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 3 && !STOPWORDS.contains(w))
        .filter(|w| seen.insert(w.to_string()))
        .map(str::to_string)
        .take(12)
        .collect()
}

/// A keyword query that matches any of the words, by prefix so that "cello" finds "cellos".
fn fts_query(text: &str) -> Option<String> {
    let words = words(text);
    if words.is_empty() {
        return None;
    }
    Some(
        words
            .iter()
            .map(|w| format!("\"{w}\"*"))
            .collect::<Vec<_>>()
            .join(" OR "),
    )
}

fn keyword_ids(conn: &Connection, sql: &str, query: &str, extra: &str) -> Vec<String> {
    let Ok(mut stmt) = conn.prepare(sql) else {
        return Vec::new();
    };
    stmt.query_map((query, extra, CANDIDATES as i64), |r| r.get::<_, String>(0))
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default()
}

/// The query as a vector, with the model that made it and that model's thresholds.
struct QueryVector {
    vector: Vec<f32>,
    model: String,
    /// Below this a vector match is not counted.
    related: f32,
    /// The stricter bar for what is added to a prompt without being asked for.
    confident: f32,
    /// How far below the best match another match may score and still count.
    margin: f32,
}

/// Stored vectors of one kind, scored against the query, best first.
fn vector_scores(conn: &Connection, kind: &str, query: &QueryVector) -> Vec<(String, f32)> {
    let (model, floor, margin) = (query.model.as_str(), query.related, query.margin);
    let query = query.vector.as_slice();
    let Ok(mut stmt) = conn
        .prepare("SELECT owner_id, vector FROM embeddings WHERE owner_kind = ?1 AND model = ?2")
    else {
        return Vec::new();
    };
    let mut scored: Vec<(String, f32)> = stmt
        .query_map((kind, model), |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
        })
        .map(|rows| {
            rows.filter_map(Result::ok)
                .map(|(id, blob)| (id, embed::dot(query, &embed::from_blob(&blob))))
                .filter(|(_, score)| *score >= floor)
                .collect()
        })
        .unwrap_or_default();
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(CANDIDATES);
    // Scores of this kind of model crowd together, so the floor alone lets weak matches
    // through. Only what comes close to the best match counts as a match at all.
    if let Some(best) = scored.first().map(|(_, score)| *score) {
        scored.retain(|(_, score)| *score >= best - margin);
    }
    scored
}

fn fuse(lists: &[Vec<String>]) -> HashMap<String, f64> {
    let mut scores = HashMap::new();
    for list in lists {
        for (rank, id) in list.iter().enumerate() {
            *scores.entry(id.clone()).or_insert(0.0) += 1.0 / (RRF_K + rank as f64 + 1.0);
        }
    }
    scores
}

/// The query as a vector, when the embedding model is available. Runs the model, so it is
/// called before the database is taken.
fn query_vector(core: &Core, text: &str) -> Option<QueryVector> {
    if text.trim().is_empty() {
        return None;
    }
    let embedder = embed::get(core)?;
    let vector = embedder.embed(&[clip(text)], true).ok()?.pop()?;
    let (related, confident, margin) = embedder.thresholds();
    Some(QueryVector {
        vector,
        model: embedder.id().to_string(),
        related,
        confident,
        margin,
    })
}

fn clip(text: &str) -> String {
    text.chars().take(EMBED_CHARS).collect()
}

/// Remembered items ranked for a text: what matches by keyword or meaning first, then the
/// most recent. Items that match nothing are not dropped, because the allowance is small
/// and a recent item is often relevant in ways no search sees.
pub fn memories(core: &Core, text: &str, limit: usize) -> Result<Vec<Value>, OpError> {
    let vector = query_vector(core, text);
    let conn = core.db();
    let items = memory::active(&conn)?;
    let mut lists = Vec::new();
    if let Some(query) = fts_query(text) {
        lists.push(keyword_ids(
            &conn,
            "SELECT memory_id FROM memory_fts WHERE memory_fts MATCH ?1 AND ?2 = '' ORDER BY bm25(memory_fts) LIMIT ?3",
            &query,
            "",
        ));
    }
    if let Some(vector) = &vector {
        lists.push(
            vector_scores(&conn, "memory", vector)
                .into_iter()
                .map(|(id, _)| id)
                .collect(),
        );
    }
    // Word overlap as the model-free signal for paraphrase the keyword index misses, with
    // preferences always counted a little relevant: they shape every reply.
    let mut overlap: Vec<(f64, String)> = items
        .iter()
        .filter_map(|m| {
            let mut score = memory::similarity(text, m["content"].as_str().unwrap_or(""));
            if m["kind"] == "preference" {
                score += 0.2;
            }
            (score > 0.0).then(|| (score, m["id"].as_str().unwrap_or("").to_string()))
        })
        .collect();
    overlap.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    lists.push(overlap.into_iter().map(|(_, id)| id).collect());

    let scores = fuse(&lists);
    let mut ranked: Vec<(f64, Value)> = items
        .into_iter()
        .map(|m| {
            let score = scores
                .get(m["id"].as_str().unwrap_or(""))
                .copied()
                .unwrap_or(0.0);
            (score, m)
        })
        .collect();
    // Stable: among equals the newest stays first.
    ranked.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    Ok(ranked.into_iter().take(limit).map(|(_, m)| m).collect())
}

/// What was said in other chats about a text, best first. Never from a private chat, never
/// from `exclude_thread` (the chat that asks), and never anything the user excluded from
/// personalization. `confident` is for snippets added to a prompt unasked: it keeps only
/// strong matches, so an ordinary message brings nothing along.
pub fn conversations(
    core: &Core,
    text: &str,
    exclude_thread: Option<&str>,
    limit: usize,
    confident: bool,
) -> Result<Vec<Value>, OpError> {
    let vector = query_vector(core, text);
    let conn = core.db();
    let skip = exclude_thread.unwrap_or("");
    let keyword = fts_query(text)
        .map(|query| {
            keyword_ids(
                &conn,
                "SELECT message_id FROM message_fts WHERE message_fts MATCH ?1 AND thread_id != ?2 ORDER BY bm25(message_fts) LIMIT ?3",
                &query,
                skip,
            )
        })
        .unwrap_or_default();
    let by_meaning: Vec<(String, f32)> = vector
        .as_ref()
        .map(|vector| vector_scores(&conn, "message", vector))
        .unwrap_or_default();
    let confident_bar = vector.as_ref().map_or(f32::MAX, |v| v.confident);
    let closeness: HashMap<&str, f32> =
        by_meaning.iter().map(|(id, s)| (id.as_str(), *s)).collect();
    let scores = fuse(&[
        keyword.clone(),
        by_meaning.iter().map(|(id, _)| id.clone()).collect(),
    ]);
    let mut ranked: Vec<(&String, &f64)> = scores.iter().collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap_or(std::cmp::Ordering::Equal));

    let excluded = memory::excluded_subjects(&conn)?;
    let asked: HashSet<String> = words(text).into_iter().collect();
    let mut found = Vec::new();
    for (id, _) in ranked {
        if found.len() >= limit {
            break;
        }
        let row = conn.query_row(
            "SELECT m.thread_id, t.title, m.role, m.content, m.created_at
             FROM messages m JOIN threads t ON t.id = m.thread_id
             WHERE m.id = ?1 AND t.mode = 'normal' AND m.thread_id != ?2",
            (id, skip),
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            },
        );
        let Ok((thread_id, title, role, content, created_at)) = row else {
            continue;
        };
        if excluded
            .iter()
            .any(|subject| memory::similarity(&content, subject) >= 0.6)
        {
            continue;
        }
        if confident {
            let shared = words(&content)
                .iter()
                .filter(|w| asked.contains(*w))
                .count();
            let close = closeness.get(id.as_str()).copied().unwrap_or(0.0);
            if shared < 2 && close < confident_bar {
                continue;
            }
        }
        found.push(json!({
            "thread_id": thread_id,
            "conversation": title,
            "said_by": if role == "user" { "the user" } else { "you" },
            "date": created_at.get(..10).unwrap_or(""),
            "text": content.chars().take(400).collect::<String>(),
        }));
    }
    Ok(found)
}

/// Snippets of other chats for the prompt, or nothing.
pub fn snippets_for_prompt(core: &Core, text: &str, thread_id: &str) -> String {
    let Ok(found) = conversations(core, text, Some(thread_id), 3, true) else {
        return String::new();
    };
    if found.is_empty() {
        return String::new();
    }
    let mut out = String::from(
        "From your earlier conversations with the user, found by search (may be out of date; use only if it helps):\n",
    );
    for hit in found {
        out.push_str(&format!(
            "- [{}, said by {}, in \"{}\"] {}\n",
            hit["date"].as_str().unwrap_or(""),
            hit["said_by"].as_str().unwrap_or(""),
            hit["conversation"].as_str().unwrap_or(""),
            hit["text"].as_str().unwrap_or("").replace('\n', " ")
        ));
    }
    out
}

/// Makes the vectors that are missing: for active memories and for the messages search may
/// find. Returns how many were made. Vectors of another model are dropped first, so a
/// changed model re-indexes everything. Does nothing without the embedding model.
pub fn index_pending(core: &Core) -> usize {
    let Some(embedder) = embed::get(core) else {
        return 0;
    };
    let model = embedder.id().to_string();
    let _ = core
        .db()
        .execute("DELETE FROM embeddings WHERE model != ?1", [&model]);
    let mut made = 0;
    loop {
        let batch: Vec<(String, String, String)> = {
            let conn = core.db();
            let mut rows = Vec::new();
            for (kind, sql) in [
                (
                    "memory",
                    "SELECT m.id, m.content FROM memories m
                     LEFT JOIN embeddings e ON e.owner_kind = 'memory' AND e.owner_id = m.id
                     WHERE m.status = 'active' AND e.owner_id IS NULL LIMIT 32",
                ),
                (
                    "message",
                    "SELECT f.message_id, f.content FROM message_fts f
                     LEFT JOIN embeddings e ON e.owner_kind = 'message' AND e.owner_id = f.message_id
                     WHERE e.owner_id IS NULL AND length(f.content) >= 12 LIMIT 32",
                ),
            ] {
                if let Ok(mut stmt) = conn.prepare(sql) {
                    let found = stmt.query_map([], |r| {
                        Ok((kind.to_string(), r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                    });
                    if let Ok(found) = found {
                        rows.extend(found.filter_map(Result::ok));
                    }
                }
            }
            rows
        };
        if batch.is_empty() {
            return made;
        }
        let texts: Vec<String> = batch.iter().map(|(_, _, text)| clip(text)).collect();
        let Ok(vectors) = embedder.embed(&texts, false) else {
            return made;
        };
        let conn = core.db();
        for ((kind, id, _), vector) in batch.iter().zip(vectors) {
            // The owner may have gone while the model ran: only store for what is still there.
            let still = if kind == "memory" {
                "SELECT 1 FROM memories WHERE id = ?2 AND status = 'active'"
            } else {
                "SELECT 1 FROM message_fts WHERE message_id = ?2"
            };
            let stored = conn.execute(
                &format!(
                    "INSERT OR REPLACE INTO embeddings(owner_kind, owner_id, model, vector)
                     SELECT ?1, ?2, ?3, ?4 WHERE EXISTS ({still})"
                ),
                (kind, id, &model, embed::to_blob(&vector)),
            );
            made += stored.unwrap_or(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversation;
    use crate::core::testing::core;
    use crate::ops::execute;
    use std::sync::Arc;

    fn said(core: &Arc<Core>, thread: &str, text: &str) {
        conversation::insert_message(&core.db(), thread, "user", text, "complete", None).unwrap();
    }

    fn chat(core: &Arc<Core>, mode: &str) -> String {
        execute(core, "thread.create", json!({ "mode": mode })).unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string()
    }

    #[test]
    fn another_chat_finds_a_normal_chat_and_never_a_private_one() {
        let (core, _, _dir) = core();
        let (normal, private, asking) = (
            chat(&core, "normal"),
            chat(&core, "private"),
            chat(&core, "normal"),
        );
        // Memory off in the normal chat: that stops saving, not being found.
        execute(
            &core,
            "thread.set_memory",
            json!({ "id": normal, "on": false }),
        )
        .unwrap();
        said(
            &core,
            &normal,
            "My sister Ines is moving to Lisbon in March",
        );
        said(
            &core,
            &private,
            "My brother Tomas is moving to Oslo in April",
        );
        let lisbon =
            conversations(&core, "where is Ines moving to", Some(&asking), 5, false).unwrap();
        assert_eq!(lisbon.len(), 1);
        assert!(lisbon[0]["text"].as_str().unwrap().contains("Lisbon"));
        for query in ["where is Tomas moving", "Oslo in April", "brother moving"] {
            let found = conversations(&core, query, Some(&asking), 5, false).unwrap();
            assert!(
                found
                    .iter()
                    .all(|h| !h["text"].as_str().unwrap().contains("Oslo")),
                "{query}"
            );
        }
        // Also not through vectors: a private message never gets one.
        crate::embed::testing::install_fake(&core);
        index_pending(&core);
        let vectors: i64 = core
            .db()
            .query_row(
                "SELECT count(*) FROM embeddings WHERE owner_kind = 'message'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(vectors, 1);
    }

    #[test]
    fn the_asking_chat_and_excluded_subjects_are_left_out() {
        let (core, _, _dir) = core();
        let (a, b) = (chat(&core, "normal"), chat(&core, "normal"));
        said(&core, &a, "My salary went up to 5000 after the review");
        said(&core, &a, "The garden fence needs painting before winter");
        assert!(
            conversations(&core, "garden fence painting", Some(&a), 5, false)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            conversations(&core, "garden fence painting", Some(&b), 5, false)
                .unwrap()
                .len(),
            1
        );
        execute(&core, "exclusion.add", json!({ "content": "salary" })).unwrap();
        assert!(
            conversations(&core, "salary review", Some(&b), 5, false)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn a_prompt_gets_snippets_only_for_a_strong_match() {
        let (core, _, _dir) = core();
        let (a, b) = (chat(&core, "normal"), chat(&core, "normal"));
        said(&core, &a, "The garden fence needs painting before winter");
        assert!(snippets_for_prompt(&core, "nice weather today", &b).is_empty());
        assert!(snippets_for_prompt(&core, "about the fence", &b).is_empty());
        assert!(snippets_for_prompt(&core, "did I paint the garden fence?", &b).contains("fence"));
    }

    #[test]
    fn meaning_finds_what_keywords_miss_and_deleting_a_chat_removes_its_vectors() {
        let (core, _, _dir) = core();
        crate::embed::testing::install_fake(&core);
        let (a, b) = (chat(&core, "normal"), chat(&core, "normal"));
        said(&core, &a, "I finally sold the old car last weekend");
        execute(
            &core,
            "memory.add",
            json!({ "kind": "fact", "content": "The user sees a doctor about their knee" }),
        )
        .unwrap();
        assert_eq!(index_pending(&core), 2);
        assert_eq!(index_pending(&core), 0);
        // Neither query shares a word with what it finds.
        let found = conversations(&core, "automobile", Some(&b), 5, false).unwrap();
        assert_eq!(found.len(), 1);
        execute(
            &core,
            "memory.add",
            json!({ "kind": "fact", "content": "The user plays the cello" }),
        )
        .unwrap();
        index_pending(&core);
        let first = memories(&core, "physician", 3).unwrap();
        assert!(first[0]["content"].as_str().unwrap().contains("doctor"));
        execute(&core, "thread.delete", json!({ "id": a })).unwrap();
        let left: i64 = core
            .db()
            .query_row(
                "SELECT count(*) FROM embeddings WHERE owner_kind = 'message'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(left, 0);
        assert!(
            conversations(&core, "sold car", Some(&b), 5, false)
                .unwrap()
                .is_empty()
        );
    }
}
