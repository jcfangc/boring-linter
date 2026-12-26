WITH refreshed AS (
    -- boring:reason[88] The signed count replaces any estimate.
    UPDATE stock SET qty = $2 WHERE id = $1 RETURNING id
)
UPDATE totals SET qty = $2 WHERE id IN (SELECT id FROM refreshed);
-- boring:reason[85] Import the signed count for one lot.
UPDATE stock SET qty = $2 WHERE id = $1;
-- boring:reason[88]
UPDATE stock SET qty = $2 WHERE id = $1;
    -- boring:reason[88] Wrong indentation.
UPDATE stock SET qty = $2 WHERE id = $1;
-- boring:reason[88] Too far from the write.

UPDATE stock SET qty = $2 WHERE id = $1;
EXPLAIN ANALYZE
UPDATE stock SET qty = $2 WHERE id = $1;
-- boring:reason[88] The import owns the final count.
UPDATE stock SET qty = $2, rev = rev + 1 WHERE id = $1;
-- boring:reason[89] This counter has no upper limit.
UPDATE stock SET qty = $2, rev = rev + 1 WHERE id = $1;
