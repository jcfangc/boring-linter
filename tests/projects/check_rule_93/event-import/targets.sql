INSERT INTO events (event_id) VALUES (1);
INSERT INTO events (event_id) VALUES (2) ON CONFLICT (event_id) DO NOTHING;
INSERT INTO events (source, event_id) VALUES ('mobile', 3) ON CONFLICT (source, event_id) DO NOTHING;
INSERT INTO events (event_id) VALUES (4) ON CONFLICT ON CONSTRAINT "events_pkey" DO NOTHING;
INSERT INTO events (event_id) VALUES (5) ON CONFLICT (event_id) WHERE active DO NOTHING;
-- boring:reason[82] This only explains overwriting the existing row.
INSERT INTO events (event_id) VALUES (6) ON CONFLICT DO NOTHING;
-- boring:reason[93] This only explains skipping a conflicting insert.
INSERT INTO events (event_id) VALUES (7) ON CONFLICT (event_id) DO UPDATE SET active = true;
-- INSERT INTO events VALUES (8) ON CONFLICT DO NOTHING;
SELECT 'INSERT INTO events VALUES (9) ON CONFLICT DO NOTHING;';
SELECT $$INSERT INTO events VALUES (10) ON CONFLICT DO NOTHING;$$;
