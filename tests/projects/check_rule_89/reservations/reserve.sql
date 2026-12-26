UPDATE stock SET qty = qty - $2 WHERE id = $1;
UPDATE stock s SET qty = coalesce(s.qty, 0) - $2 WHERE id = $1 RETURNING qty;
UPDATE stock SET (qty, reserved) = (reserved, reserved + 1) WHERE qty >= $1;
UPDATE stock s SET (qty, reserved) = ROW(s.qty - $2, s.reserved + $2) WHERE id = $1;
UPDATE stock SET "Qty" = "Qty"::int + $1;
UPDATE stock SET qty = qty - $2, rev = rev + 1 WHERE id = $1 AND rev = $3;
UPDATE stock SET note = CASE WHEN note IS NULL THEN $2 ELSE 'reserved' END WHERE id = $1;
