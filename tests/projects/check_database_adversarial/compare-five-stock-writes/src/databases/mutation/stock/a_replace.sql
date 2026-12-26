SELECT quantity FROM stock WHERE id = $1;
UPDATE stock SET quantity = $2 WHERE id = $1 RETURNING quantity;
