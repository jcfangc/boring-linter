WITH reserved AS (
    UPDATE STOCK AS s SET (quantity, reserved_at) = (s.quantity - $1, now())
    WHERE id = $2 RETURNING id
)
SELECT * FROM reserved;
