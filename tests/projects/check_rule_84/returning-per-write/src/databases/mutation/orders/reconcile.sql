WITH expired AS (
    DELETE FROM orders WHERE expired
), archived AS (
    UPDATE orders SET archived = true WHERE closed RETURNING id
)
UPDATE orders SET paid = true WHERE id = $1;
WITH changed AS (
    UPDATE orders SET received = true WHERE id = $1
)
DELETE FROM orders WHERE cancelled RETURNING *;
WITH change AS (
    WITH picked AS (SELECT id FROM orders WHERE closed)
    DELETE FROM orders WHERE id IN (SELECT id FROM picked)
)
SELECT 1;
EXPLAIN UPDATE orders SET paid = true WHERE id = $1;
EXPLAIN (ANALYZE FALSE) DELETE FROM orders WHERE closed;
EXPLAIN ANALYZE
DELETE FROM orders WHERE cancelled;
EXPLAIN (ANALYZE ON) WITH touched AS (
    UPDATE orders SET paid = true WHERE id = $1
)
SELECT 1;
