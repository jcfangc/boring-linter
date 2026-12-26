(SELECT id FROM jobs FOR UPDATE) FOR SHARE;
(SELECT j.id FROM jobs j, queues q WHERE j.queue_id = q.id FOR UPDATE OF j) FOR SHARE;
(SELECT j.id FROM jobs j, queues q WHERE j.queue_id = q.id FOR UPDATE) FOR SHARE OF q;
((SELECT j.id FROM jobs j, queues q FOR UPDATE OF j) FOR SHARE OF q) FOR SHARE;
(SELECT j.id FROM jobs j, queues q WHERE j.queue_id = q.id FOR UPDATE OF j) FOR SHARE OF q;
SELECT id FROM jobs WHERE EXISTS ((SELECT 1 FROM queues q WHERE q.id = jobs.queue_id)) FOR UPDATE;
