-- One row while a profile that was dropped or cleared is still to be written again from what
-- is remembered. It outlives a restart, and a profile that never existed is not due.
CREATE TABLE memory_profile_due (
  id INTEGER PRIMARY KEY CHECK (id = 1)
);
