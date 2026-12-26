-- boring:reason[58] Serialize reservations with the pending job scan.
SELECT id FROM jobs FOR UPDATE;
-- boring:reason[90] Rebalance every queue in this batch.
SELECT id FROM queues FOR SHARE;
-- boring:reason[58] Coordinate with the job runners.
-- boring:reason[90] Include every job regardless of its current queue.
SELECT id FROM jobs FOR UPDATE;
SELECT id FROM jobs WHERE id = $1 FOR SHARE;
WITH pending AS (
    -- boring:reason[90] Freeze the full queue for export.
    SELECT id FROM jobs FOR SHARE
)
SELECT id FROM pending;
SELECT 'FOR SHARE', $$SELECT id FROM jobs FOR UPDATE$$;
-- SELECT id FROM jobs FOR UPDATE;
