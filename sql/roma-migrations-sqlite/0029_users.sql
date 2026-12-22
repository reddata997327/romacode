-- Converted from db/migrations/0029_users.sql
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY,
    username TEXT NOT NULL
                   CONSTRAINT users_username_nonblank,
    display_name TEXT NOT NULL DEFAULT '',
    email TEXT,
    password_hash TEXT,
    source TEXT NOT NULL DEFAULT 'local'
                   CONSTRAINT users_source_valid
                   CHECK (source IN ('local', 'oidc', 'saml', 'ldap', 'scim')),
    is_break_glass INTEGER NOT NULL DEFAULT FALSE
                   CONSTRAINT users_break_glass_local
                   CHECK (NOT is_break_glass OR source = 'local'),
    disabled_at TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    last_login_at TEXT,
    CONSTRAINT users_password_local_only CHECK (password_hash IS NULL OR source = 'local')
);

CREATE TABLE IF NOT EXISTS user_identities (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    provider_id TEXT NOT NULL CONSTRAINT user_identities_provider_nonblank CHECK (provider_id <> ''),
    subject TEXT NOT NULL CONSTRAINT user_identities_subject_nonblank CHECK (subject <> ''),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    CONSTRAINT uq_user_identities_provider_subject UNIQUE (provider_id, subject)
);

CREATE INDEX IF NOT EXISTS idx_user_identities_user ON user_identities (user_id);

CREATE TABLE IF NOT EXISTS user_sessions (
    id TEXT PRIMARY KEY CONSTRAINT user_sessions_id_nonblank CHECK (id <> ''),
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    expires_at TEXT NOT NULL,
    last_seen_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    revoked_at TEXT,
    user_agent TEXT NOT NULL DEFAULT ''
                 CONSTRAINT user_sessions_user_agent_len CHECK (octet_length(user_agent) <= 512),
    client_ip TEXT NOT NULL DEFAULT ''
                 CONSTRAINT user_sessions_client_ip_len CHECK (octet_length(client_ip) <= 64)
);

CREATE INDEX IF NOT EXISTS idx_user_sessions_user ON user_sessions (user_id);

CREATE INDEX IF NOT EXISTS idx_user_sessions_expires ON user_sessions (expires_at);
