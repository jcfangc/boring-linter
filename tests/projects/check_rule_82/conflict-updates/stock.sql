INSERT INTO inventory.stock (id, quantity) VALUES (1, 5), (2, 4)
ON CONFLICT (id) WHERE active
DO UPDATE SET quantity = excluded.quantity WHERE stock.quantity < excluded.quantity
RETURNING id;

INSERT INTO "Stock" (id, quantity) VALUES (3, 7)
on /* keep the constraint */ conflict on constraint "Stock_pkey"
do update set quantity = excluded.quantity;

WITH arrived AS (
    INSERT INTO deliveries (id, quantity) VALUES (5, 1)
    ON CONFLICT (id) DO UPDATE SET quantity = excluded.quantity RETURNING id, quantity
), recorded AS (
    -- boring:reason[82] This cache holds only the most recent count.
    INSERT INTO last_count SELECT * FROM arrived
    ON CONFLICT (id) DO UPDATE SET quantity = excluded.quantity RETURNING id, quantity
), stored AS (
    INSERT INTO warehouse SELECT * FROM recorded
    ON CONFLICT (id) DO UPDATE SET quantity = excluded.quantity RETURNING id, quantity
)
INSERT INTO inventory.stock SELECT * FROM stored
ON CONFLICT (id) DO UPDATE SET quantity = excluded.quantity;

WITH refreshed AS (
    WITH incoming AS (SELECT id, quantity FROM deliveries)
    INSERT INTO warehouse SELECT * FROM incoming
    ON CONFLICT (id) DO UPDATE SET quantity = excluded.quantity RETURNING id
) SELECT id FROM refreshed;

-- boring:reason[82] All previous measurements remain in the audit log.
INSERT INTO stock VALUES (8, 2) ON CONFLICT (id) DO UPDATE SET quantity = 2;
-- boring:reason[58] The preceding transaction has its own purpose.
INSERT INTO stock VALUES (9, 1) ON CONFLICT (id) DO UPDATE SET quantity = 1;
