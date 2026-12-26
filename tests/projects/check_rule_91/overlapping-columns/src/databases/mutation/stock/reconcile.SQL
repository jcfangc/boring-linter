-- boring:reason[91] The reconciliation job runs while new reservations are suspended.
INSERT INTO stock (id, quantity) VALUES ($1, $2)
ON CONFLICT (id) DO UPDATE SET quantity = excluded.quantity;
-- boring:reason[85] Reconcile only items with a completed physical count.
UPDATE stock SET quantity = $2 WHERE id = $1;
