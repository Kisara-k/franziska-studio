-- M4: personal memory and ongoing topics.

-- kind: fact | preference | aspiration | experience | circumstance | interpretation
-- certainty: confirmed (stated or corrected by the user) | tentative (inferred, may be wrong)
-- status: active | removed (the user removed this derived item; it must not come back)
CREATE TABLE memories (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL,
  content TEXT NOT NULL,
  certainty TEXT NOT NULL DEFAULT 'confirmed',
  status TEXT NOT NULL DEFAULT 'active',
  origin TEXT NOT NULL,              -- user (entered directly) | conversation (saved by the character)
  source_thread TEXT,                -- conversation it came from, when there is one
  source_excerpt TEXT,               -- what was said, kept so the item can be checked
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  source_journal TEXT,               -- journal entry it was learned from; source_thread is then NULL
  concerns_on TEXT,                  -- YYYY-MM-DD when the item is about one particular day
  raised_at TEXT                     -- when a follow-up rule raised that day with the user
);
CREATE INDEX memories_status ON memories(status, kind);

-- Things the user asked never to be used for personalization. Checked whenever a memory is
-- proposed, also when retained sources are processed again.
CREATE TABLE exclusions (
  id TEXT PRIMARY KEY,
  content TEXT NOT NULL,
  created_at TEXT NOT NULL
);

-- An ongoing personal topic the character keeps continuity on.
CREATE TABLE topics (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  summary TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT 'open',   -- open | closed
  thread_id TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
