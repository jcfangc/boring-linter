UPDATE apples SET ripe = true FROM inventory WHERE apples.id = inventory.id;
INSERT INTO purchases (apple_id) SELECT id FROM inventory;
