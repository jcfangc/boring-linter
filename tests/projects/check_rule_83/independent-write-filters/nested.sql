WITH removed AS (
    DELETE
    FROM orders RETURNING id
), reset AS (
    UPDATE accounts SET due = 0 WHERE TRUE RETURNING id
), retained AS (
    UPDATE apples SET price = 1 WHERE id = $1 RETURNING id
)
UPDATE
    reports SET ready = false;
WITH picked AS (SELECT id FROM orders WHERE due)
DELETE FROM accounts;
WITH deleted AS (
    DELETE FROM logs RETURNING id
)
SELECT id FROM deleted WHERE id > 1;
EXPLAIN ANALYZE
UPDATE orders SET due = true;
EXPLAIN (ANALYZE ON, BUFFERS)
WITH released AS (
    UPDATE orders SET due = false RETURNING id
)
DELETE FROM logs WHERE TRUE;
