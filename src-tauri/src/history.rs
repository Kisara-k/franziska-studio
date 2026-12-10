//! The history of what the character remembers and writes (R13): wording that was replaced
//! or removed, and when. Triggers in migration 008 fill the table; this module only shows
//! and erases it. Nothing here is offered to the character, and nothing else reads the
//! table, so what was removed never comes back into use through it.

use crate::core::{Core, OpError, OpResult, parse};
use crate::ops::{OpDef, Risk};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

const LIST_LIMIT: i64 = 500;

/// Newest first, each beside what the item says now (`now` is null when it is gone).
fn op_list(core: &Arc<Core>, _input: Value) -> OpResult {
    let conn = core.db();
    let mut stmt = conn.prepare(
        "SELECT h.id, h.at, h.kind, h.item_id, h.change, h.label, h.text,
           CASE h.kind
             WHEN 'memory' THEN coalesce(
               (SELECT content FROM memories WHERE id = h.item_id AND status = 'active'),
               (SELECT n.content FROM memories m JOIN memories n ON n.id = m.superseded_by
                 WHERE m.id = h.item_id AND n.status = 'active'))
             WHEN 'profile' THEN (SELECT content FROM memory_profile WHERE id = 1)
             WHEN 'topic' THEN (SELECT summary FROM topics WHERE id = h.item_id)
             WHEN 'journal' THEN (SELECT body FROM journal WHERE id = h.item_id)
           END
         FROM history h ORDER BY h.id DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map([LIST_LIMIT], |r| {
        Ok(json!({
            "id": r.get::<_, i64>(0)?, "at": r.get::<_, String>(1)?, "kind": r.get::<_, String>(2)?,
            "item_id": r.get::<_, String>(3)?, "change": r.get::<_, String>(4)?,
            "label": r.get::<_, String>(5)?, "text": r.get::<_, String>(6)?,
            "now": r.get::<_, Option<String>>(7)?,
        }))
    })?;
    Ok(json!(rows.collect::<Result<Vec<_>, _>>()?))
}

#[derive(Deserialize)]
struct EraseInput {
    id: Option<i64>,
    #[serde(default)]
    all: bool,
}

/// Erases one entry, or all of them. Only the history: a removed memory keeps its own
/// record, which is what stops it from being learned again.
fn op_erase(core: &Arc<Core>, input: Value) -> OpResult {
    let input: EraseInput = parse(input)?;
    let erased = match (input.id, input.all) {
        (Some(id), false) => core
            .db()
            .execute("DELETE FROM history WHERE id = ?1", [id])?,
        (None, true) => core.db().execute("DELETE FROM history", [])?,
        _ => return Err(OpError::invalid("Name one entry, or ask for all")),
    };
    if input.id.is_some() && erased == 0 {
        return Err(OpError::not_found("The history entry"));
    }
    core.emit("history.changed", json!({}));
    Ok(json!({ "erased": erased }))
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "history.list",
            "What was remembered or written before",
            Risk::Read,
            op_list,
        ),
        OpDef::new(
            "history.erase",
            "Erase history entries",
            Risk::Write,
            op_erase,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::execute;

    fn remember(core: &Arc<Core>, content: &str) -> Value {
        execute(
            core,
            "memory.remember",
            json!({ "kind": "fact", "content": content }),
        )
        .unwrap()
    }

    fn entries(core: &Arc<Core>) -> Vec<Value> {
        execute(core, "history.list", Value::Null)
            .unwrap()
            .as_array()
            .unwrap()
            .clone()
    }

    #[test]
    fn adding_keeps_nothing() {
        let (core, _, _dir) = core();
        remember(&core, "The user plays the cello");
        execute(
            &core,
            "topic.note",
            json!({ "title": "House move", "summary": "Looking at flats" }),
        )
        .unwrap();
        execute(&core, "journal.save", json!({ "body": "A quiet day." })).unwrap();
        execute(
            &core,
            "memory.set_profile",
            json!({ "content": "A cellist." }),
        )
        .unwrap();
        assert!(entries(&core).is_empty());
    }

    #[test]
    fn a_correction_keeps_the_old_wording_once_beside_the_new() {
        let (core, _, _dir) = core();
        let item = remember(&core, "The user plays the cello");
        execute(
            &core,
            "memory.update",
            json!({ "id": item["id"], "content": "The user plays the viola" }),
        )
        .unwrap();
        // Saved again unchanged, and confirmed: neither is a change of wording.
        execute(
            &core,
            "memory.update",
            json!({ "id": item["id"], "content": "The user plays the viola", "confirm": true }),
        )
        .unwrap();
        let all = entries(&core);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0]["kind"], "memory");
        assert_eq!(all[0]["change"], "replaced");
        assert_eq!(all[0]["text"], "The user plays the cello");
        assert_eq!(all[0]["now"], "The user plays the viola");
        assert!(all[0]["at"].as_str().unwrap().ends_with('Z'));
    }

    #[test]
    fn removing_keeps_the_text_once_and_the_memory_stays_forgotten_after_erasing() {
        let (core, _, _dir) = core();
        let item = remember(&core, "The user has a dog called Bruno");
        execute(&core, "memory.remove", json!({ "id": item["id"] })).unwrap();
        let all = entries(&core);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0]["change"], "removed");
        assert_eq!(all[0]["text"], "The user has a dog called Bruno");
        assert_eq!(all[0]["now"], Value::Null);

        execute(&core, "history.erase", json!({ "id": all[0]["id"] })).unwrap();
        assert!(entries(&core).is_empty());
        let again = execute(
            &core,
            "memory.remember",
            json!({ "kind": "fact", "content": "The user has a dog called Bruno" }),
        )
        .unwrap_err();
        assert_eq!(again.code, "excluded");
        // Refusing it again wrote nothing new into the history either.
        assert!(entries(&core).is_empty());
    }

    #[test]
    fn a_memory_replaced_by_learning_is_kept_beside_what_replaced_it() {
        let (core, _, _dir) = core();
        let old = remember(&core, "The user lives in Leipzig");
        let input =
            parse(json!({ "kind": "fact", "content": "The user moved to Hamburg in March" }))
                .unwrap();
        crate::memory::supersede(&core, old["id"].as_str().unwrap(), input, None).unwrap();
        let all = entries(&core);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0]["change"], "replaced");
        assert_eq!(all[0]["text"], "The user lives in Leipzig");
        assert_eq!(all[0]["now"], "The user moved to Hamburg in March");
    }

    #[test]
    fn the_profile_and_topics_keep_what_was_replaced_and_removed() {
        let (core, _, _dir) = core();
        let set = |content: &str| {
            execute(&core, "memory.set_profile", json!({ "content": content })).unwrap()
        };
        set("A cellist.");
        set("A cellist.");
        set("A violist.");
        set("");
        let note = |summary: &str| {
            execute(
                &core,
                "topic.note",
                json!({ "title": "House move", "summary": summary }),
            )
            .unwrap()
        };
        let topic = note("Looking at flats");
        note("Signed the lease");
        execute(&core, "topic.close", json!({ "id": topic["id"] })).unwrap();
        execute(&core, "topic.delete", json!({ "id": topic["id"] })).unwrap();

        let seen: Vec<(String, String, String)> = entries(&core)
            .iter()
            .rev()
            .map(|e| {
                let s = |k: &str| e[k].as_str().unwrap().to_string();
                (s("kind"), s("change"), s("text"))
            })
            .collect();
        let row = |k: &str, c: &str, t: &str| (k.to_string(), c.to_string(), t.to_string());
        assert_eq!(
            seen,
            vec![
                row("profile", "replaced", "A cellist."),
                row("profile", "removed", "A violist."),
                row("topic", "replaced", "Looking at flats"),
                row("topic", "removed", "Signed the lease"),
            ]
        );
        assert_eq!(entries(&core)[0]["label"], "House move");
    }

    #[test]
    fn a_journal_entry_being_written_keeps_only_the_wording_before_the_first_save() {
        let (core, _, _dir) = core();
        let save = |id: &Value, body: &str| {
            execute(
                &core,
                "journal.save",
                json!({ "id": id, "body": body, "title": "Monday", "date": "2026-12-07" }),
            )
            .unwrap()
        };
        let entry = execute(&core, "journal.save", json!({ "body": "A" })).unwrap();
        let id = &entry["id"];
        // Still being written: nothing came before.
        save(id, "A quiet");
        assert!(entries(&core).is_empty());

        let earlier = "strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-11 minutes')";
        core.db()
            .execute(&format!("UPDATE journal SET created_at = {earlier}"), [])
            .unwrap();
        save(id, "A quiet day.");
        save(id, "A quiet day, mostly.");
        // The learner's own bookkeeping is not a change of wording.
        core.db()
            .execute("UPDATE journal SET learned_body = body", [])
            .unwrap();
        let all = entries(&core);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0]["text"], "A quiet");
        assert_eq!(all[0]["now"], "A quiet day, mostly.");

        core.db()
            .execute(&format!("UPDATE history SET at = {earlier}"), [])
            .unwrap();
        save(id, "A loud day.");
        assert_eq!(entries(&core).len(), 2);

        execute(&core, "journal.delete", json!({ "id": id })).unwrap();
        let all = entries(&core);
        assert_eq!(all.len(), 3);
        assert_eq!(all[0]["change"], "removed");
        assert_eq!(all[0]["text"], "A loud day.");
        assert_eq!(all[0]["label"], "2026-12-07 Monday");
    }

    #[test]
    fn erasing_takes_one_entry_or_all_and_says_which() {
        let (core, events, _dir) = core();
        for content in [
            "The user has a parrot called Bruno",
            "The user works night shifts",
        ] {
            let item = remember(&core, content);
            execute(&core, "memory.remove", json!({ "id": item["id"] })).unwrap();
        }
        assert_eq!(entries(&core).len(), 2);
        assert_eq!(
            execute(&core, "history.erase", json!({})).unwrap_err().code,
            "invalid_input"
        );
        assert_eq!(
            execute(&core, "history.erase", json!({ "id": 9999 }))
                .unwrap_err()
                .code,
            "not_found"
        );
        execute(&core, "history.erase", json!({ "all": true })).unwrap();
        assert!(entries(&core).is_empty());
        assert!(
            events
                .lock()
                .unwrap()
                .iter()
                .any(|(t, _)| t == "history.changed")
        );
    }

    #[test]
    fn no_history_operation_is_offered_to_the_character() {
        assert!(ops().iter().all(|op| op.tool.is_none()));
    }
}
