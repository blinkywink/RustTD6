-- RustTD6 crash reports (src/crash.js): one row per crash signature, newest report kept.
-- Apply once: see README.md.
CREATE TABLE IF NOT EXISTS crashes (
  signature TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  version TEXT NOT NULL,
  count INTEGER NOT NULL,
  first_seen INTEGER NOT NULL,
  last_seen INTEGER NOT NULL,
  latest_report TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS crashes_last_seen ON crashes (last_seen);
