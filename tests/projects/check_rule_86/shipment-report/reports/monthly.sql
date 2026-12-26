CREATE TABLE
    reporting.dispatches AS SELECT id FROM shipments;
CREATE TEMP TABLE pending ON COMMIT DROP AS
    WITH open_orders AS MATERIALIZED (SELECT id FROM orders WHERE NOT closed)
    SELECT id FROM open_orders WITH DATA;
CREATE UNLOGGED TABLE recent AS (SELECT id FROM shipments WHERE ready) WITH DATA;

WITH recent_ids AS (SELECT id FROM recent)
SELECT id
INTO TEMPORARY TABLE selected
FROM recent_ids;
SELECT id INTO reporting.latest FROM selected;

-- boring:reason[86] Retain the exact manifest for the next audit.
CREATE TABLE audit.manifest AS SELECT id FROM shipments;
-- boring:reason[86] Keep one stable sample for both validation passes.
SELECT id INTO TEMP sample FROM shipments ORDER BY random() LIMIT 10;
-- boring:reason[59] The monthly report is final.
CREATE TEMPORARY TABLE totals AS SELECT count(*) AS total FROM shipments;
CREATE TABLE IF NOT EXISTS reporting.snapshot AS TABLE shipments WITH DATA;
