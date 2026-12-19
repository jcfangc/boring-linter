ALTER TABLE IF EXISTS public."Orders"
    ADD COLUMN IF NOT EXISTS "state" text NOT NULL DEFAULT 'open',
    ADD COLUMN total bigint GENERATED ALWAYS AS (units * price) STORED,
    ADD is_paid boolean NOT NULL DEFAULT false;
