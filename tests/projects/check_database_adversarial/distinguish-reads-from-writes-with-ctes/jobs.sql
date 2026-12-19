SELECT state FROM queue.jobs WHERE id = 42;
WITH claim AS (SELECT 42 AS id)
UPDATE queue.jobs SET state = 'running' FROM claim WHERE jobs.id = claim.id;
DELETE FROM queue.jobs WHERE id = 43;

SELECT state FROM queue.jobs WHERE id = 42;
WITH claim AS (SELECT 42 AS id)
DELETE FROM queue.jobs USING claim WHERE jobs.id = claim.id;
UPDATE queue.jobs SET state = 'running' WHERE id = 44;

SELECT state FROM archive.jobs WHERE id = 42;
WITH claim AS (SELECT 42 AS id)
UPDATE queue.jobs SET state = 'running' FROM claim WHERE jobs.id = claim.id;

WITH pending AS (SELECT id FROM queue.jobs WHERE state = 'queued')
SELECT id FROM pending;
DELETE FROM queue.jobs WHERE id = 45;

WITH removed AS (DELETE FROM archive.jobs WHERE id = 42 RETURNING id)
SELECT id FROM removed;
UPDATE archive.jobs SET state = 'done' WHERE id = 43;

WITH claimed AS (SELECT id FROM queue.jobs)
UPDATE archive.jobs SET state = 'done' FROM claimed WHERE jobs.id = claimed.id;
DELETE FROM queue.jobs WHERE id = 46;

WITH claimed AS (SELECT id FROM queue.jobs)
DELETE FROM archive.jobs USING claimed WHERE jobs.id = claimed.id;
UPDATE queue.jobs SET state = 'running' WHERE id = 47;

WITH claimed AS (SELECT id FROM queue.jobs)
INSERT INTO archive.jobs (id) SELECT id FROM claimed;
DELETE FROM queue.jobs WHERE id = 48;
