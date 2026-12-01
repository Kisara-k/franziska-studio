-- M7: habits, wellbeing, journal, goals, outcomes and activity records.

-- days: JSON array of weekdays the habit is meant for, 0 = Monday ... 6 = Sunday.
-- status: active | paused. A paused habit is intentionally resting, not failing.
CREATE TABLE habits (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  days TEXT NOT NULL DEFAULT '[0,1,2,3,4,5,6]',
  remind_time TEXT,              -- local HH:MM, optional
  status TEXT NOT NULL DEFAULT 'active',
  pause_note TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE habit_logs (
  id TEXT PRIMARY KEY,
  habit_id TEXT NOT NULL REFERENCES habits(id) ON DELETE CASCADE,
  date TEXT NOT NULL,            -- local YYYY-MM-DD
  created_at TEXT NOT NULL,
  UNIQUE (habit_id, date)
);

-- A dated self-report. Every value is optional; nothing is inferred.
-- source: manual | conversation
CREATE TABLE checkins (
  id TEXT PRIMARY KEY,
  at TEXT NOT NULL,              -- instant it describes
  mood INTEGER,                  -- 1 to 5
  energy INTEGER,
  stress INTEGER,
  sleep_hours REAL,
  note TEXT NOT NULL DEFAULT '',
  source TEXT NOT NULL DEFAULT 'manual',
  created_at TEXT NOT NULL
);

CREATE TABLE journal (
  id TEXT PRIMARY KEY,
  date TEXT NOT NULL,
  title TEXT NOT NULL DEFAULT '',
  body TEXT NOT NULL,
  source TEXT NOT NULL DEFAULT 'manual',
  thread_id TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  learned_body TEXT              -- the body background learning last read; NULL: never read
);

-- kind: goal (something being worked toward) | aspiration (a hope; not work to schedule)
-- status: active | achieved | dropped
CREATE TABLE goals (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  notes TEXT NOT NULL DEFAULT '',
  kind TEXT NOT NULL DEFAULT 'goal',
  status TEXT NOT NULL DEFAULT 'active',
  target_date TEXT,
  progress INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

-- Something the user tried and how it went, as they reported it.
CREATE TABLE outcomes (
  id TEXT PRIMARY KEY,
  date TEXT NOT NULL,
  activity TEXT NOT NULL,
  situation TEXT NOT NULL DEFAULT '',
  result TEXT NOT NULL DEFAULT '',
  helped INTEGER,                -- 1 helped, 0 did not, NULL unsure
  source TEXT NOT NULL DEFAULT 'manual',
  created_at TEXT NOT NULL
);

-- Which application was in front, recorded only with the user's opt-in. No screen content.
CREATE TABLE activity (
  id TEXT PRIMARY KEY,
  started_at TEXT NOT NULL,
  ended_at TEXT NOT NULL,
  app TEXT NOT NULL,
  title TEXT NOT NULL DEFAULT ''
);
CREATE INDEX activity_time ON activity(started_at);
