-- boring:reason[84] 批量清理允许删除零行，只统计删除总数。
DELETE FROM orders WHERE expired_at < $1;
UPDATE orders SET paid = true WHERE id = $1 RETURNING id;
DELETE FROM orders WHERE cancelled RETURNING 1;
UPDATE orders SET note = 'RETURNING id' WHERE id = $1; -- RETURNING id
DELETE FROM orders WHERE "returning" /* RETURNING * */;
DELETE FROM orders WHERE closed; DELETE FROM orders WHERE expired;
SELECT 'DELETE FROM orders', $$UPDATE orders SET paid = true$$;
-- UPDATE orders SET paid = true;
