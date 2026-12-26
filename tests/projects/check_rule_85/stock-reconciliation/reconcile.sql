WITH retired AS (
    DELETE FROM stock WHERE retired RETURNING id
), counted AS (
    -- boring:reason[85] 盘点后仅修正这件商品的库存数。
    UPDATE stock SET count = $2 WHERE id = $1 RETURNING id
)
UPDATE stock_feed SET applied = true WHERE id IN (SELECT id FROM counted) RETURNING id;
EXPLAIN (ANALYZE ON, BUFFERS) WITH applied AS (
    UPDATE stock SET count = $2 WHERE id = $1 RETURNING id
)
DELETE FROM stock_feed WHERE id IN (SELECT id FROM applied) RETURNING id;
EXPLAIN ANALYZE
DELETE FROM stock WHERE retired;
WITH expired AS (
    DELETE FROM stock_feed WHERE expired RETURNING id
)
INSERT INTO expired_feed SELECT * FROM expired;
PREPARE reset AS
UPDATE stock SET count = 0;
CREATE RULE retire AS ON DELETE TO stock DO ALSO
DELETE FROM stock_feed WHERE id = OLD.id;
