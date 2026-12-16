-- The agent token (spec 6.6): at most one. Only the SHA-256 is stored.
CREATE TABLE agent_token (
  id         INTEGER PRIMARY KEY CHECK (id = 1),
  token_hash BLOB NOT NULL,
  created_at TEXT NOT NULL
);
