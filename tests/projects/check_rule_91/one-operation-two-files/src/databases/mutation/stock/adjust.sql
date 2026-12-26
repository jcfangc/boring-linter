UPDATE stock SET quantity = quantity - $1 WHERE id = $2;
UPDATE stock SET quantity = quantity + $1 WHERE id = $2;
