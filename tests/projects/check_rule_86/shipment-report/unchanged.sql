CREATE TABLE shipments (id bigint PRIMARY KEY, ready boolean, dispatched boolean, priority boolean);
CREATE TABLE template AS SELECT id FROM shipments WITH NO DATA;
CREATE TEMP TABLE shell AS
    WITH sample AS MATERIALIZED (SELECT id FROM shipments)
    SELECT id FROM sample WITH NO DATA;
WITH ready AS (SELECT id FROM shipments WHERE ready),
     open_items AS NOT MATERIALIZED (SELECT id FROM ready)
SELECT id FROM open_items JOIN ready USING (id);
INSERT INTO dispatch_log SELECT id FROM shipments;
CREATE VIEW current_ids AS SELECT id FROM shipments;
CREATE MATERIALIZED VIEW daily_ids AS SELECT id FROM shipments;
-- SELECT id INTO pending FROM shipments;
SELECT 'CREATE TABLE t AS SELECT 1' AS "MATERIALIZED", $$WITH a AS MATERIALIZED (SELECT 1)$$;
