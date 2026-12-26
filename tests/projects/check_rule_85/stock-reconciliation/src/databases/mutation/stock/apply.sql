INSERT INTO stock (id, count) VALUES ($1, $2)
ON CONFLICT (id) DO UPDATE SET count = excluded.count;
UPDATE stock SET count = $2 WHERE id = $1 RETURNING count;
DELETE FROM stock WHERE id = $1 RETURNING id;
-- boring:reason[85] Every stored count is stale after the recall.
UPDATE stock SET count = 0;
-- boring:reason[83] This deployment retires every SKU.
-- boring:reason[84] The caller checks the affected count.
DELETE FROM stock;
-- boring:reason[85] On shipment, deduct only the shipped quantity from the ordered SKU.
UPDATE stock SET count = count - $2 WHERE id = $1 RETURNING count;
