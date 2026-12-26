CREATE PROCEDURE refresh_stock() LANGUAGE SQL BEGIN ATOMIC
    EXPLAIN WITH old AS (DELETE FROM stock RETURNING *)
        INSERT INTO stock SELECT * FROM old ON CONFLICT (id) DO UPDATE SET units = 0;
    CREATE TEMP TABLE blank AS
        WITH gone AS (DELETE FROM stock RETURNING *),
             copied AS MATERIALIZED (SELECT * FROM gone)
        SELECT * FROM copied WITH NO DATA;
    CREATE TEMP TABLE kept AS SELECT * FROM stock;
    TRUNCATE TABLE staging;
    UPDATE stock SET units = 0;
    INSERT INTO stock VALUES (1, 1) ON CONFLICT (id) DO UPDATE SET units = 1;
END;
CREATE TEMP TABLE empty AS
    WITH added AS (
        INSERT INTO stock VALUES (2, 2) ON CONFLICT (id) DO UPDATE SET units = 2 RETURNING *
    ) SELECT * FROM added WITH NO DATA;
CREATE RULE audit_stock AS ON UPDATE TO stock DO ALSO NOTIFY stock_changed;
