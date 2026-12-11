-- Sigil telemetry, schema 0010: optional screenshot attachments sent with player feedback.
-- Kept for the same 30-day retention window as diagnostics.

CREATE TABLE IF NOT EXISTS diagnostic_attachments (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  diagnostic_id INTEGER NOT NULL,
  created_at INTEGER NOT NULL,
  name TEXT NOT NULL,
  mime TEXT NOT NULL,
  bytes INTEGER NOT NULL,
  data TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS diagnostic_attachments_diag ON diagnostic_attachments (diagnostic_id);
CREATE INDEX IF NOT EXISTS diagnostic_attachments_created ON diagnostic_attachments (created_at);
