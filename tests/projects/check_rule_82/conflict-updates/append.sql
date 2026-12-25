INSERT INTO stock_log VALUES (1, 3);
INSERT INTO stock VALUES (1, 3) ON CONFLICT (id) DO NOTHING;
UPDATE stock SET quantity = 7 WHERE id = 1;
MERGE INTO stock s USING arrivals a ON s.id = a.id WHEN MATCHED THEN UPDATE SET quantity = a.quantity;
-- INSERT INTO stock VALUES (1, 2) ON CONFLICT (id) DO UPDATE SET quantity = 2;
SELECT 'INSERT INTO stock VALUES (1, 2) ON CONFLICT (id) DO UPDATE SET quantity = 2;';
SELECT $body$INSERT INTO stock VALUES (1, 2) ON CONFLICT (id) DO UPDATE SET quantity = 2;$body$;
/* INSERT INTO stock VALUES (1, 2) ON CONFLICT (id) DO UPDATE SET quantity = 2; */
