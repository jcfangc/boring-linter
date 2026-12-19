UPDATE accounts SET balance = a.total FROM (aggregates a JOIN batches b ON a.batch_id = b.id);
SELECT a.total FROM (aggregates a JOIN batches b ON a.batch_id = b.id);
UPDATE accounts SET balance = (SELECT max(a.total) FROM (aggregates a JOIN batches b ON a.batch_id = b.id));
