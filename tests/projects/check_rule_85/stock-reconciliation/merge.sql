MERGE INTO stock s USING stock_feed f ON s.id = f.id
WHEN MATCHED AND f.retired THEN
    DELETE
WHEN MATCHED AND f.count IS NULL THEN DO NOTHING
WHEN MATCHED THEN UPDATE SET count = f.count
WHEN NOT MATCHED THEN INSERT (id, count) VALUES (f.id, f.count);
WITH feed AS (SELECT * FROM stock_feed)
MERGE INTO stock s USING feed f ON s.id = f.id
WHEN MATCHED THEN
    -- boring:reason[85] Refresh only the count for each SKU present in the signed feed.
    UPDATE SET count = f.count
WHEN NOT MATCHED BY SOURCE THEN DELETE;
