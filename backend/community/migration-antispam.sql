-- Navaja Labs Community API: antispam rate-limit storage.
-- Stores only a short-lived SHA-256 fingerprint of the visitor IP, never the raw IP.
CREATE TABLE IF NOT EXISTS submission_limits (
  fingerprint TEXT PRIMARY KEY,
  window_started INTEGER NOT NULL,
  count INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_submission_limits_window ON submission_limits(window_started);