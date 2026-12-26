WITH
    "Ready"(id) AS
        MATERIALIZED (SELECT id FROM shipments WHERE ready),
    -- boring:reason[86] Use the same sample for parcel totals and empty shipments.
    sample_ids AS MATERIALIZED (SELECT id FROM "Ready" ORDER BY random() LIMIT 10),
    weights AS (
        WITH charges AS MATERIALIZED (SELECT id, weight FROM parcels)
        SELECT id, sum(weight) AS total FROM charges JOIN sample_ids USING (id) GROUP BY id
    )
SELECT sample_ids.id, weights.total FROM sample_ids LEFT JOIN weights USING (id);

WITH sent AS MATERIALIZED (
    UPDATE shipments SET dispatched = true WHERE ready RETURNING id
)
INSERT INTO dispatch_log SELECT id FROM sent;

UPDATE shipments SET priority = true WHERE id IN (
    WITH urgent AS MATERIALIZED (SELECT shipment_id FROM escalations)
    SELECT shipment_id FROM urgent
);

WITH a AS MATERIALIZED (SELECT id FROM shipments), b AS MATERIALIZED (SELECT id FROM a)
SELECT id FROM b;
