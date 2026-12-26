UPDATE stock SET updated_at = now() WHERE id = $1;
EXPLAIN UPDATE stock SET quantity = 0;
CREATE TEMP TABLE empty AS
WITH reset AS (UPDATE stock SET quantity = 0 RETURNING *)
SELECT * FROM reset WITH NO DATA;
INSERT INTO stock (id, quantity) VALUES ($1, $2) ON CONFLICT DO NOTHING;
DELETE FROM stock WHERE id = $1;
