UPDATE stock SET id = $1, qty = $2 WHERE id = $1;
UPDATE stock s SET id = $1::int, qty = $2 WHERE $1 = s.id;
UPDATE stock SET (id, qty) = (1, $2) WHERE (id) = 1;
UPDATE stock SET id = $1, qty = $2 WHERE id = $3 OR id = $1;
UPDATE stock SET id = $1 WHERE id = $1;
UPDATE stock SET id = $1, qty = $2 WHERE id = $3;
UPDATE stock SET id = $1, qty = $2 WHERE id = $1 AND qty = $3;
