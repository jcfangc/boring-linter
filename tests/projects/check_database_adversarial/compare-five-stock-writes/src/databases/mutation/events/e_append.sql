INSERT INTO events (product_id, delta) VALUES ($1, $2) RETURNING id;
