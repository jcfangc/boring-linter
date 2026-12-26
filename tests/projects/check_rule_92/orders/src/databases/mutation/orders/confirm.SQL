-- Only pending orders can be confirmed.
UPDATE orders SET status = 'confirmed'
WHERE id = $1 AND status = 'pending'
RETURNING id;
