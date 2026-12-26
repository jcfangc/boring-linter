SELECT quantity, stamp FROM stock WHERE id = $1;
UPDATE stock SET quantity = $2, stamp = stamp + 1
WHERE id = $1 AND stamp = $3
RETURNING quantity, stamp;
