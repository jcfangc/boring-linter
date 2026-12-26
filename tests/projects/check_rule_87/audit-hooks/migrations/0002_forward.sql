CREATE OR REPLACE RULE forward_orders AS ON INSERT TO shop.orders DO ALSO (
    INSERT INTO audit.history VALUES (NEW.id, 'order;received');
    INSERT INTO warehouse.pending VALUES (NEW.id);
);
CREATE RULE keep_queue AS ON DELETE TO warehouse.pending DO INSTEAD NOTHING;
