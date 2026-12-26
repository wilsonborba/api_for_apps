-- Schema only. Normalized 1-to-1 scalar user profile details extending defaultdb_user
-- without altering defaultdb_user.
CREATE TABLE IF NOT EXISTS public.user_profile_details (
    user_uuid_id VARCHAR(64) NOT NULL PRIMARY KEY REFERENCES public.defaultdb_user(uuid_id),
    avatar_reference VARCHAR(255),
    bio TEXT,
    address_line VARCHAR(255),
    city VARCHAR(120),
    state_region VARCHAR(120),
    postal_code VARCHAR(32),
    country_code VARCHAR(8),
    timezone VARCHAR(64),
    locale VARCHAR(16),
    theme_mode VARCHAR(16) NOT NULL DEFAULT 'system'
        CHECK (theme_mode IN ('system', 'light', 'dark')),
    minimal_3d_mode BOOLEAN NOT NULL DEFAULT FALSE,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);
