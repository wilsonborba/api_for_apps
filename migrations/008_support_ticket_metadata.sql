-- Metadata columns and constraints for support tickets.
-- Existing ticket rows receive safe defaults and are never deleted or rewritten.
-- NOT VALID keeps legacy rows unchecked while PostgreSQL enforces new writes.
ALTER TABLE public.defaultdb_support_ticket
    ADD COLUMN IF NOT EXISTS category VARCHAR(32) NOT NULL DEFAULT 'general',
    ADD COLUMN IF NOT EXISTS priority VARCHAR(16) NOT NULL DEFAULT 'normal',
    ADD COLUMN IF NOT EXISTS assigned_admin_id VARCHAR(64),
    ADD COLUMN IF NOT EXISTS resolved_at TIMESTAMPTZ;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'support_ticket_category_check'
          AND conrelid = 'public.defaultdb_support_ticket'::regclass
    ) THEN
        ALTER TABLE public.defaultdb_support_ticket
            ADD CONSTRAINT support_ticket_category_check
            CHECK (category IN ('bug', 'account', 'feature', 'general')) NOT VALID;
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'support_ticket_priority_check'
          AND conrelid = 'public.defaultdb_support_ticket'::regclass
    ) THEN
        ALTER TABLE public.defaultdb_support_ticket
            ADD CONSTRAINT support_ticket_priority_check
            CHECK (priority IN ('low', 'normal', 'high', 'urgent')) NOT VALID;
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS support_ticket_category_priority_idx
    ON public.defaultdb_support_ticket(category, priority);
CREATE INDEX IF NOT EXISTS support_ticket_assigned_admin_idx
    ON public.defaultdb_support_ticket(assigned_admin_id)
    WHERE assigned_admin_id IS NOT NULL;
