-- M12: chat memory modes, search over memory and past conversations, background learning.

-- mode: normal (may be referenced by other chats) | private (never referenced, never updates
-- memory; otherwise kept like any chat). Fixed when the chat is created.
ALTER TABLE threads ADD COLUMN mode TEXT NOT NULL DEFAULT 'normal';
-- Normal chats: whether this chat updates long-term memory. Controls writing only.
ALTER TABLE threads ADD COLUMN memory_writes INTEGER NOT NULL DEFAULT 1;
-- Private chats: whether this chat may read long-term memory and other chats.
ALTER TABLE threads ADD COLUMN use_memory INTEGER NOT NULL DEFAULT 1;

-- Whether background learning may read this message. Decided when the message is sent, so
-- switching memory off and on inside one chat is exact.
ALTER TABLE messages ADD COLUMN memory_eligible INTEGER NOT NULL DEFAULT 1;

-- origin gains: background (learned from a conversation afterwards).
-- status gains: superseded (replaced by a newer item; never recalled, never learned again).
ALTER TABLE memories ADD COLUMN valid_from TEXT;
ALTER TABLE memories ADD COLUMN superseded_by TEXT;

-- Keyword indexes. They store the text with the id of its row, because the rows have text
-- keys and no stable rowid to point at. Maintained by the code that changes the rows; a
-- message of a private chat is never written here.
CREATE VIRTUAL TABLE memory_fts USING fts5(
  content, memory_id UNINDEXED, tokenize = 'unicode61 remove_diacritics 2'
);
CREATE VIRTUAL TABLE message_fts USING fts5(
  content, message_id UNINDEXED, thread_id UNINDEXED, tokenize = 'unicode61 remove_diacritics 2'
);
INSERT INTO memory_fts(content, memory_id) SELECT content, id FROM memories WHERE status = 'active';
INSERT INTO message_fts(content, message_id, thread_id)
  SELECT content, id, thread_id FROM messages
  WHERE role IN ('user', 'assistant') AND status = 'complete' AND content != '';

-- Meaning vectors of memories and messages, by the model that made them.
-- owner_kind: memory | message.
CREATE TABLE embeddings (
  owner_kind TEXT NOT NULL,
  owner_id TEXT NOT NULL,
  model TEXT NOT NULL,
  vector BLOB NOT NULL,
  PRIMARY KEY (owner_kind, owner_id)
);

-- How far background learning has read each chat. Empty at first: every eligible message
-- not yet read is read once.
CREATE TABLE memory_watermarks (
  thread_id TEXT PRIMARY KEY REFERENCES threads(id) ON DELETE CASCADE,
  seq INTEGER NOT NULL,
  updated_at TEXT NOT NULL
);

-- The short profile of the user that accompanies every message. One row. When the user
-- edited it, background learning leaves it alone.
CREATE TABLE memory_profile (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  content TEXT NOT NULL,
  edited_by_user INTEGER NOT NULL DEFAULT 0,
  updated_at TEXT NOT NULL
);
