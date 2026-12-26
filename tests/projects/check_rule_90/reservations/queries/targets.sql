SELECT j.id FROM jobs j JOIN queues q ON q.id = j.queue_id FOR UPDATE;
SELECT j.id FROM jobs j, queues q WHERE q.id = j.queue_id FOR SHARE;
SELECT j.id FROM (jobs j JOIN queues q ON q.id = j.queue_id) WHERE j.id = $1 FOR UPDATE;
SELECT j.id FROM jobs j JOIN queues q ON q.id = j.queue_id
WHERE j.id = $1 FOR UPDATE OF j FOR SHARE;
SELECT j.id FROM jobs j JOIN queues q ON q.id = j.queue_id FOR UPDATE OF j FOR SHARE OF q;
SELECT j.id FROM jobs j JOIN queues q ON q.id = j.queue_id WHERE j.id = $1 FOR UPDATE OF j;
SELECT j.id FROM jobs j, queues q WHERE q.id = j.queue_id FOR UPDATE OF j FOR SHARE OF q;
SELECT j.id FROM jobs j JOIN queues q ON q.id = j.queue_id;
SELECT j.id FROM (SELECT j.id FROM jobs j JOIN queues q ON q.id = j.queue_id) j
WHERE j.id = $1 FOR SHARE;
