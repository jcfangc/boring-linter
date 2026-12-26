MERGE INTO inventory AS i USING snapshot AS s ON i.id = s.id
WHEN MATCHED AND s.discontinued THEN DELETE
WHEN MATCHED THEN
    UPDATE SET price = s.price
WHEN NOT MATCHED THEN INSERT (id, price) VALUES (s.id, s.price);
