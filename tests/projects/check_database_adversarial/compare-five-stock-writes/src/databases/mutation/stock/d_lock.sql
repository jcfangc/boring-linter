BEGIN;
SELECT quantity FROM stock WHERE id = $1 FOR UPDATE;
-- boring:reason[88] The same transaction holds the product row lock from read through replacement.
UPDATE stock SET quantity = $2 WHERE id = $1 RETURNING quantity;
COMMIT;
