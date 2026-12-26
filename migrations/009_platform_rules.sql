-- Schema only. No seed rows and no destructive changes.
-- Dynamic platform rules scoped globally (scope_app_id IS NULL) or to one registered application.
CREATE TABLE IF NOT EXISTS public.platform_rules (
    id VARCHAR(64) NOT NULL PRIMARY KEY,
    scope_app_id VARCHAR(64) REFERENCES public.defaultdb_app(id) ON DELETE CASCADE,
    rule_key VARCHAR(128) NOT NULL CHECK (length(trim(rule_key)) BETWEEN 1 AND 128),
    rule_value TEXT NOT NULL,
    value_type VARCHAR(16) NOT NULL DEFAULT 'string'
        CHECK (value_type IN ('string', 'boolean', 'integer', 'decimal')),
    description TEXT,
    is_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    updated_by_uuid_id VARCHAR(64) REFERENCES public.defaultdb_user(uuid_id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE UNIQUE INDEX IF NOT EXISTS platform_rules_scope_key_idx
    ON public.platform_rules ((COALESCE(scope_app_id, '__global__')), rule_key);

CREATE INDEX IF NOT EXISTS platform_rules_scope_enabled_idx
    ON public.platform_rules (scope_app_id, is_enabled, rule_key);
