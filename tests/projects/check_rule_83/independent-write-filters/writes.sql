UPDATE apples SET price = (SELECT min(price) FROM offers WHERE active);
DELETE FROM orders USING (SELECT id FROM stores WHERE closed) AS closed_stores;
UPDATE apples SET price = offers.price FROM offers RETURNING id;
DELETE FROM logs RETURNING id;
uPdAtE apples SET exported = true WhErE /* selected batch */ (((TrUe)));
DELETE FROM logs WHERE (
    -- Release every reservation.
    (TRUE)
);
DELETE FROM queue; UPDATE counters SET total = 0;
