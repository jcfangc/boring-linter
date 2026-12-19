SELECT (SELECT count(*) FROM orders o JOIN payments p ON o.id = p.order_id)
FROM orders o
JOIN payments p ON o.id = p.order_id;
SELECT o.id FROM orders o JOIN payments p ON o.id = p.refund_id;
SELECT o.id FROM orders o JOIN payments p ON o.id = p.order_id;
