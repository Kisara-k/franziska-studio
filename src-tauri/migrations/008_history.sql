-- A history of what the character remembers and writes (R13): only wording that was replaced
-- or removed. The current wording is in its own record, so an addition stores nothing.
-- Triggers fill the table, so no write path has to know about it. Nothing but `history.list`
-- and `history.erase` reads or changes it: recall and learning never see it.

CREATE TABLE history (
  id      INTEGER PRIMARY KEY AUTOINCREMENT,
  at      TEXT NOT NULL,
  kind    TEXT NOT NULL CHECK (kind IN ('memory', 'profile', 'topic', 'journal')),
  item_id TEXT NOT NULL,
  change  TEXT NOT NULL CHECK (change IN ('replaced', 'removed')),
  -- What names the item when it is gone: a topic's title, a journal entry's day and title.
  label   TEXT NOT NULL DEFAULT '',
  text    TEXT NOT NULL
);
CREATE INDEX history_item ON history(kind, item_id);

-- Memories are never deleted: a removed or superseded one keeps its row and changes status.
CREATE TRIGGER history_memory_reworded AFTER UPDATE OF content ON memories
WHEN OLD.content IS NOT NEW.content AND OLD.status = 'active'
BEGIN
  INSERT INTO history(at, kind, item_id, change, text)
  VALUES (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 'memory', OLD.id, 'replaced', OLD.content);
END;

CREATE TRIGGER history_memory_retired AFTER UPDATE OF status ON memories
WHEN OLD.status = 'active' AND NEW.status IN ('removed', 'superseded')
BEGIN
  INSERT INTO history(at, kind, item_id, change, text)
  VALUES (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 'memory', OLD.id,
          CASE NEW.status WHEN 'superseded' THEN 'replaced' ELSE 'removed' END, OLD.content);
END;

CREATE TRIGGER history_profile_reworded AFTER UPDATE OF content ON memory_profile
WHEN OLD.content IS NOT NEW.content
BEGIN
  INSERT INTO history(at, kind, item_id, change, text)
  VALUES (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 'profile', 'profile', 'replaced', OLD.content);
END;

CREATE TRIGGER history_profile_removed AFTER DELETE ON memory_profile
BEGIN
  INSERT INTO history(at, kind, item_id, change, text)
  VALUES (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 'profile', 'profile', 'removed', OLD.content);
END;

CREATE TRIGGER history_topic_reworded AFTER UPDATE OF summary ON topics
WHEN OLD.summary IS NOT NEW.summary AND OLD.summary <> ''
BEGIN
  INSERT INTO history(at, kind, item_id, change, label, text)
  VALUES (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 'topic', OLD.id, 'replaced', OLD.title, OLD.summary);
END;

CREATE TRIGGER history_topic_removed AFTER DELETE ON topics
BEGIN
  INSERT INTO history(at, kind, item_id, change, label, text)
  VALUES (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 'topic', OLD.id, 'removed', OLD.title, OLD.summary);
END;

-- An entry is saved again and again while it is written. An entry begun within the last ten
-- minutes has no earlier wording worth keeping, and of repeated saves within ten minutes
-- only the wording before the first is kept.
CREATE TRIGGER history_journal_reworded AFTER UPDATE OF body ON journal
WHEN OLD.body IS NOT NEW.body
 AND julianday(OLD.created_at) <= julianday('now') - 10.0 / 1440
 AND NOT EXISTS (
   SELECT 1 FROM history
   WHERE kind = 'journal' AND item_id = OLD.id AND change = 'replaced'
     AND julianday(at) > julianday('now') - 10.0 / 1440)
BEGIN
  INSERT INTO history(at, kind, item_id, change, label, text)
  VALUES (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 'journal', OLD.id, 'replaced',
          trim(OLD.date || ' ' || OLD.title), OLD.body);
END;

CREATE TRIGGER history_journal_removed AFTER DELETE ON journal
BEGIN
  INSERT INTO history(at, kind, item_id, change, label, text)
  VALUES (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), 'journal', OLD.id, 'removed',
          trim(OLD.date || ' ' || OLD.title), OLD.body);
END;
