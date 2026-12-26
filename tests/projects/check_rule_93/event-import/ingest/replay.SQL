INSERT INTO inbox (source, event_id) VALUES ($1, $2)
on /* replay */ conflict do nothing RETURNING event_id;

WITH accepted AS (
    INSERT INTO events (source, event_id) SELECT source, event_id FROM inbox
    ON CONFLICT DO NOTHING RETURNING event_id
), queued AS (
    -- boring:reason[93] Any existing delivery makes this replay redundant.
    INSERT INTO deliveries (event_id) SELECT event_id FROM accepted
    ON CONFLICT DO NOTHING RETURNING event_id
)
INSERT INTO receipts (event_id) SELECT event_id FROM queued ON CONFLICT DO NOTHING;
