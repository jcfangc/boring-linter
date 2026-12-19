WITH deleted AS (DELETE FROM apples USING batches WHERE apples.id = batches.id RETURNING apples.id)
INSERT INTO history (id) SELECT id FROM deleted;
