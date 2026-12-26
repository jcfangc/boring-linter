-- boring:reason[87] Every writer goes through this table, including the scheduled import.
CREATE RULE sync AS ON UPDATE TO stock DO ALSO (
    UPDATE reservations SET available = NEW.quantity WHERE item_id = NEW.id;
    -- boring:reason[85] Only this item's cached quote depends on the updated stock.
    DELETE FROM quotes WHERE item_id = NEW.id;
);
CREATE RULE keep AS ON DELETE TO history DO INSTEAD NOTHING;
SELECT 'end; CREATE RULE', $$ UPDATE inventory SET quantity = 0; $$;
