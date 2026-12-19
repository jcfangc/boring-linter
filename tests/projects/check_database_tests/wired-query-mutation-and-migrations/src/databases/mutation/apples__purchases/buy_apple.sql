WITH sold AS (DELETE FROM apples WHERE id = $1 RETURNING id, price)
INSERT INTO purchases (apple_id, price) SELECT id, price FROM sold;
