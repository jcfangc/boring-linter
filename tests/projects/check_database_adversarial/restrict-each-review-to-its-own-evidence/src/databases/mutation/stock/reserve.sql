-- boring:reason[85] The guarded balance is the admission point for one product.
UPDATE stock SET quantity = quantity - $2
WHERE product_id = $1 AND $2 > 0 AND quantity >= $2
RETURNING quantity;

-- boring:reason[84] We only need the affected row count.
DELETE FROM stock;

-- boring:reason[83] Every row must be recomputed after a change in units.
-- boring:reason[85] Each balance uses the old unit and only quantity is rescaled.
UPDATE stock SET quantity = quantity * 10;

INSERT INTO stock VALUES ($1, $2)
ON CONFLICT (product_id) DO UPDATE SET quantity = excluded.quantity;
