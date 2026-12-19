WITH claim AS (
    SELECT id FROM jobs ORDER BY id LIMIT 1 FOR UPDATE SKIP LOCKED
) SELECT id FROM claim;
SELECT priority FROM public.jobs AS j WHERE j.id = 1;
-- Keep the queue owner's priority in sync.
UPDATE PUBLIC.jobs SET priority = 2 WHERE id = 1;
SELECT id FROM archive.jobs;
DELETE FROM public.jobs WHERE id = 3;
