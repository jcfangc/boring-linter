UPDATE stock SET quantity = quantity - $2
WHERE id = $1 AND $2 > 0 AND quantity >= $2
RETURNING quantity;
