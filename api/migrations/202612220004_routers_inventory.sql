-- Router inventory registered by admins. Heartbeats remain the source of live status.
CREATE TABLE IF NOT EXISTS routers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    site TEXT NOT NULL DEFAULT '',
    model TEXT NOT NULL DEFAULT '',
    management_address TEXT NOT NULL DEFAULT '',
    platform TEXT NOT NULL DEFAULT '',
    latitude DOUBLE PRECISION,
    longitude DOUBLE PRECISION,
    notes TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS routers_created_at_idx ON routers (created_at DESC);
