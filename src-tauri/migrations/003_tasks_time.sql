-- M5: tasks, focus sessions, reminders, notifications and the operation log.

CREATE TABLE tasks (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  notes TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT 'open',      -- open | done
  priority INTEGER NOT NULL DEFAULT 0,      -- 0 none, 1 low, 2 medium, 3 high
  due_date TEXT,                            -- local calendar date YYYY-MM-DD
  planned_date TEXT,                        -- local calendar date it is planned for
  estimate_minutes INTEGER,
  project TEXT NOT NULL DEFAULT '',
  goal_id TEXT,
  parent_id TEXT REFERENCES tasks(id) ON DELETE SET NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  completed_at TEXT
);
CREATE INDEX tasks_status ON tasks(status, planned_date);

-- A focus session persists its deadline and pause state; remaining time is derived, never
-- counted down in storage. At most one session is running or paused.
-- status: running | paused | completed | stopped
CREATE TABLE focus_sessions (
  id TEXT PRIMARY KEY,
  task_id TEXT REFERENCES tasks(id) ON DELETE SET NULL,
  label TEXT NOT NULL DEFAULT '',
  planned_ms INTEGER NOT NULL,
  status TEXT NOT NULL,
  started_at TEXT NOT NULL,
  ends_at TEXT,                 -- absolute instant while running
  remaining_ms INTEGER,         -- while paused
  focused_ms INTEGER NOT NULL DEFAULT 0,  -- time actually focused, set when the session ends or pauses
  resumed_at TEXT,              -- start of the current running stretch
  revision INTEGER NOT NULL DEFAULT 0,    -- bumps on every pause, resume and stop
  finished_at TEXT
);
CREATE INDEX focus_status ON focus_sessions(status);

-- status: scheduled | due | dismissed | cancelled
CREATE TABLE reminders (
  id TEXT PRIMARY KEY,
  text TEXT NOT NULL,
  due_at TEXT NOT NULL,          -- absolute instant (UTC)
  status TEXT NOT NULL DEFAULT 'scheduled',
  link_kind TEXT,                -- task | habit | session | rule
  link_id TEXT,
  missed INTEGER NOT NULL DEFAULT 0,   -- it came due while the application was not running
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  fired_at TEXT
);
CREATE INDEX reminders_due ON reminders(status, due_at);

-- What the user was, or was not, told. The record of intent is separate from delivery:
-- `delivered` says whether a system notification was requested, `suppressed` why not.
CREATE TABLE notifications (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL,            -- focus | reminder | habit | info
  title TEXT NOT NULL,
  body TEXT NOT NULL DEFAULT '',
  link_kind TEXT,
  link_id TEXT,
  occurrence TEXT UNIQUE,        -- stable occurrence id: one notification per occurrence
  delivered INTEGER NOT NULL DEFAULT 0,
  suppressed TEXT,
  created_at TEXT NOT NULL,
  read_at TEXT
);

-- Results of agent-initiated operations by request, so that repeating the same execution
-- returns the first result instead of acting twice.
CREATE TABLE op_log (
  request_id TEXT PRIMARY KEY,
  op TEXT NOT NULL,
  result TEXT NOT NULL,
  created_at TEXT NOT NULL
);
