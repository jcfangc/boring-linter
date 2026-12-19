MERGE INTO apples a USING purchases p ON a.id = p.apple_id WHEN MATCHED THEN UPDATE SET ripe = true;
