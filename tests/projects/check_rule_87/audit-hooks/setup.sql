-- boring:reason[77] A transient schema is needed to replay this import.
CREATE TRIGGER replay AFTER INSERT ON orders EXECUTE FUNCTION record_order();
-- boring:reason[87] All clients must preserve the imported history.
CREATE RULE keep AS ON DELETE TO history DO INSTEAD NOTHING;
-- boring:reason[87]
CREATE RULE no_edit AS ON UPDATE TO history DO INSTEAD NOTHING;
