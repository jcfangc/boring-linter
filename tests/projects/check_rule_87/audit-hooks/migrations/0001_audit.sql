CREATE TRIGGER "Audit Orders"
    AFTER INSERT OR DELETE ON shop.orders
    FOR EACH ROW EXECUTE FUNCTION audit.record_order();

create /* replace the existing hook */ or replace trigger "Audit Orders"
    after update of status on shop.orders
    for each row when (old.status is distinct from new.status)
    execute function audit.record_order();

CREATE CONSTRAINT TRIGGER verify_total
    AFTER INSERT ON shop.orders DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE PROCEDURE shop.verify_total();

-- boring:reason[87] Every writer must record only changes to the shipping address.
CREATE TRIGGER audit_address AFTER UPDATE OF address ON shop.orders
    FOR EACH ROW EXECUTE FUNCTION audit.record_address();

CREATE RULE protect_history AS ON DELETE TO audit.history DO INSTEAD NOTHING;
CREATE OR REPLACE RULE protect_history AS ON DELETE TO audit.history
    WHERE OLD.locked DO INSTEAD NOTHING;
-- boring:reason[87] All imports must also publish new orders for the warehouse.
CREATE RULE notify_warehouse AS ON INSERT TO shop.orders
    DO ALSO INSERT INTO warehouse.pending VALUES (NEW.id);
