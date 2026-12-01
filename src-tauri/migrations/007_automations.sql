-- M8: automation rules and the record of each time one came due.

-- A rule is what the user authorized: a trigger, conditions, one action and how it may be
-- delivered. `revision` bumps on every change, and a run stores the revision it ran.
-- `cursor` is the instant up to which the trigger has been considered: a rule fires only
-- for what happens after it was last saved or enabled.
CREATE TABLE rules (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  enabled INTEGER NOT NULL DEFAULT 0,
  trigger TEXT NOT NULL,                 -- JSON, see ext/automations.rs
  conditions TEXT NOT NULL DEFAULT '[]', -- JSON array
  action TEXT NOT NULL,                  -- JSON
  notify INTEGER NOT NULL DEFAULT 1,     -- record a notification for the result
  speak INTEGER NOT NULL DEFAULT 0,      -- the character may say something about it
  revision INTEGER NOT NULL DEFAULT 1,
  cursor TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

-- One row per occurrence, written before anything is executed or delivered. The unique
-- occurrence id is what prevents a second run across ticks and restarts.
-- status: running | completed | failed | skipped | missed | interrupted
CREATE TABLE rule_runs (
  id TEXT PRIMARY KEY,
  rule_id TEXT NOT NULL,
  rule_name TEXT NOT NULL,
  revision INTEGER NOT NULL,
  occurrence TEXT NOT NULL UNIQUE,
  due_at TEXT NOT NULL,
  status TEXT NOT NULL,
  detail TEXT NOT NULL DEFAULT '',
  spoke INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);
CREATE INDEX rule_runs_rule ON rule_runs(rule_id, due_at);
