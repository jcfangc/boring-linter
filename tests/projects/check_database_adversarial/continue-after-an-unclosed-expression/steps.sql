SELECT (1 + ;
;;
BEGIN;
WITH candidates AS MATERIALIZED (SELECT id FROM expired)
DELETE FROM jobs WHERE id IN (SELECT id FROM candidates);
COMMIT;
SELECT 1 AS a AS b;
TRUNCATE expired;
SELECT 'unterminated
