-- Converted from db/migrations/0028_proxy_pool.sql
CREATE TABLE IF NOT EXISTS proxy_pool (
    id INTEGER PRIMARY KEY,
    label TEXT NOT NULL CHECK (length(trim(label)) > 0),
    address TEXT NOT NULL,
    address_hash TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT true,
    active INTEGER NOT NULL DEFAULT false,
    egress_ip TEXT,
    last_check_at TEXT,
    last_check_ok INTEGER,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    CONSTRAINT proxy_pool_address_hash_key UNIQUE (address_hash),
    CONSTRAINT proxy_pool_active_enabled CHECK (NOT active OR enabled)
);

CREATE UNIQUE INDEX IF NOT EXISTS proxy_pool_one_active ON proxy_pool ((true)) WHERE active;
