WITH held AS (
    UPDATE stock SET qty = qty - 1 WHERE id = $1 RETURNING id
)
UPDATE totals SET qty = qty - 1 WHERE id IN (SELECT id FROM held) AND qty > 0;
-- boring:reason[89] Unrestricted increments count every attempt.
UPDATE stock SET attempts = attempts + 1 WHERE id = $1;
-- boring:reason[85] Only this caller's reservation changes.
UPDATE stock SET qty = qty - 1 WHERE id = $1;
/* boring:reason[89] Inside a block. */
UPDATE stock SET qty = qty - 1 WHERE id = $1;
-- boring:reason[89]
UPDATE stock SET qty = qty - 1 WHERE id = $1;
EXPLAIN ANALYZE
UPDATE stock SET qty = qty - 1 WHERE id = $1;
