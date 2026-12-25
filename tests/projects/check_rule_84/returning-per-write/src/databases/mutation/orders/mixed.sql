INSERT INTO orders (id, paid) VALUES ($1, true)
ON CONFLICT (id) DO UPDATE SET paid = true;
MERGE INTO orders o USING incoming i ON o.id = i.id
WHEN MATCHED AND i.paid THEN UPDATE SET paid = true
WHEN MATCHED THEN DELETE;
DELETE FROM orders;
UPDATE orders SET paid = true RETURNING id;
-- boring:reason[83] The entire order history is archived at once.
UPDATE orders SET archived = true;
-- boring:reason[84] This cleanup only needs a total.
DELETE FROM orders WHERE TRUE;
UPDATE orders SET paid = true WHERE id = $1 RETURNING id;
