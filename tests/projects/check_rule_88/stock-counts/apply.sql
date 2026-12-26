UPDATE stock SET qty = $2 WHERE id = $1 RETURNING qty;
UPDATE stock SET qty = CAST((($2)) AS integer) WHERE id = $1;
UPDATE stock SET (qty, "Lot") = (($2)::int, $3) WHERE id = $1;
UPDATE stock SET (qty, note) = ROW($2, upper($3)) WHERE id = $1;
UPDATE stock SET note = $1;
