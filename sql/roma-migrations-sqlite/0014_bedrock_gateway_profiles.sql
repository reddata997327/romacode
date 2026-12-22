-- Converted from db/migrations/0014_bedrock_gateway_profiles.sql
ALTER TABLE llm_profiles ADD COLUMN custom_headers TEXT NOT NULL DEFAULT '';
