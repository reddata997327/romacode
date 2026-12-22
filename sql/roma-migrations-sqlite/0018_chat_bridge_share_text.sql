-- Converted from db/migrations/0018_chat_bridge_share_text.sql
ALTER TABLE chat_bridges ADD COLUMN share_text INTEGER NOT NULL DEFAULT false;
