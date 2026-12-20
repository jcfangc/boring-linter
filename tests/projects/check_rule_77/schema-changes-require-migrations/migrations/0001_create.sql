CREATE TABLE apples(id bigint);
CREATE INDEX apples_id ON apples(id);
ALTER TABLE apples ADD COLUMN weight numeric;
DROP INDEX apples_id;
SELECT id INTO snapshot FROM apples;
