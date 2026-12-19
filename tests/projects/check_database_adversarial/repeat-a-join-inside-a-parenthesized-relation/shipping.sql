SELECT o.id FROM (orders o JOIN shipments s ON o.id = s.order_id);
SELECT count(*) FROM (orders o JOIN shipments s ON o.id = s.order_id);
