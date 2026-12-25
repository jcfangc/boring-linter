UPDATE apples SET price = $1 WHERE id = $2;
DELETE FROM orders WHERE EXISTS (SELECT 1 FROM stores);
UPDATE apples SET exported = true WHERE TRUE AND active;
DELETE FROM orders WHERE 1 = 1;
DELETE FROM orders WHERE false;
UPDATE apples SET exported = true WHERE true::boolean;
DELETE FROM orders WHERE (SELECT TRUE);
UPDATE apples SET exported = true WHERE "true";
SELECT 'DELETE FROM orders', $$UPDATE apples SET exported = true$$;
-- DELETE FROM orders;
SELECT id FROM orders FOR UPDATE;
INSERT INTO apples (id) VALUES ($1) ON CONFLICT (id) DO UPDATE SET price = 0;
MERGE INTO apples AS a USING offers AS o ON a.id = o.id
WHEN MATCHED AND o.active THEN UPDATE SET price = o.price
WHEN MATCHED THEN DELETE;
EXPLAIN DELETE FROM orders WHERE TRUE;
EXPLAIN (ANALYZE false) UPDATE apples SET exported = true;
EXPLAIN (ANALYZE 'off') WITH removed AS (
    DELETE FROM apples RETURNING id
) UPDATE reports SET ready = false;
TRUNCATE logs;
