-- Converted from db/migrations/0008_traffic_evidence_rewrite_flag.sql
ALTER TABLE traffic_evidence_snapshots ADD COLUMN rewritten boolean NOT NULL DEFAULT false;

ALTER TABLE traffic_evidence_snapshots ADD COLUMN rewrite_rule_ids bigint NOT NULL DEFAULT '[]';
