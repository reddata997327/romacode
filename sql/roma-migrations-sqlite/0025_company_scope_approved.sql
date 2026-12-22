-- Converted from db/migrations/0025_company_scope_approved.sql
ALTER TABLE company_scope ADD COLUMN approved_by_operator INTEGER NOT NULL DEFAULT FALSE;
