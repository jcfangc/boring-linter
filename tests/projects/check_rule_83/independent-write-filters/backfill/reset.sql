WITH removed AS (
    -- boring:reason[83] Rebuild the whole cache from the event log.
    DELETE FROM reports RETURNING id
)
UPDATE counters SET total = 0;
-- boring:reason[58] Transaction locks all account rows.
DELETE FROM orders;
-- boring:reason[83] All customers migrate at once.
UPDATE customers SET version = 2 WHERE TRUE;
