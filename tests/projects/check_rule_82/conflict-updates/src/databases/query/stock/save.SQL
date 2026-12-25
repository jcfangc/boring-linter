SELECT quantity FROM stock WHERE id = $1;
INSERT INTO stock VALUES ($1, $2) ON CONFLICT (id) DO UPDATE SET quantity = excluded.quantity;
