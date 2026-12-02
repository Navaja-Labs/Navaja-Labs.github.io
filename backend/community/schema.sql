PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS topics (
  id TEXT PRIMARY KEY,
  category TEXT NOT NULL CHECK (category IN ('preguntas','ideas','showcase','colaboracion')),
  title TEXT NOT NULL,
  author TEXT NOT NULL,
  body TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'published' CHECK (status IN ('published','hidden')),
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS replies (
  id TEXT PRIMARY KEY,
  topic_id TEXT NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
  author TEXT NOT NULL,
  body TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'published' CHECK (status IN ('published','hidden')),
  created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_topics_created ON topics(status, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_topics_category ON topics(status, category, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_replies_topic ON replies(topic_id, status, created_at);