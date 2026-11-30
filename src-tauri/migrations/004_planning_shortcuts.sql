-- M6: schedule, planned times and shortcuts.

ALTER TABLE tasks ADD COLUMN planned_time TEXT;   -- local HH:MM on planned_date, optional

-- Fixed commitments on the schedule (appointments, blocks), in local time.
CREATE TABLE events (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  date TEXT NOT NULL,          -- YYYY-MM-DD
  start_time TEXT NOT NULL,    -- HH:MM
  end_time TEXT NOT NULL,      -- HH:MM
  notes TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE INDEX events_date ON events(date, start_time);

-- kind: internal (a named operation with fixed input) | launch (an application, file,
-- folder or address the user configured) | agent (text sent to the character)
CREATE TABLE shortcuts (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  kind TEXT NOT NULL,
  payload TEXT NOT NULL,       -- JSON
  hotkey TEXT,                 -- global key combination, optional
  in_wheel INTEGER NOT NULL DEFAULT 1,
  enabled INTEGER NOT NULL DEFAULT 1,
  position INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
