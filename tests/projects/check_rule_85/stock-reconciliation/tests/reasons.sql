-- boring:reason[85]
UPDATE stock SET count = 1;
-- boring:reason[85] This comment is separated by a blank line.

DELETE FROM stock;
    -- boring:reason[85] Indentation does not match.
DELETE FROM stock;
SELECT 1; -- boring:reason[85] Trailing text cannot explain the next line.
DELETE FROM stock;
-- boring:reason[85] Only expired test fixtures may be purged between runs.
DELETE FROM stock WHERE expired;
DELETE FROM stock WHERE recalled;
