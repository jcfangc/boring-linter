INSERT INTO inventory (id, price) VALUES ($1, $2)
ON CONFLICT (id) DO UPDATE SET price = excluded.price;
