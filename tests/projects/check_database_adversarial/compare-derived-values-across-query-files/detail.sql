SELECT CASE WHEN paid_at IS NULL THEN 'Due' ELSE 'Paid' END FROM orders;
SELECT id FROM orders WHERE EXISTS (SELECT 1 FROM payments WHERE payments.order_id = orders.id);
SELECT a.id FROM accounts a JOIN orders o ON a.id = o.account_id;
