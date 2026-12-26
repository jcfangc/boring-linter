UPDATE orders SET status = 'cancelled'
WHERE id = $1 AND status = 'pending'
RETURNING id;
