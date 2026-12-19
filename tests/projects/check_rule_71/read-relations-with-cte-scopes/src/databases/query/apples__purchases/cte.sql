WITH a AS (SELECT * FROM apples),
p AS (SELECT * FROM purchases JOIN a ON true)
SELECT * FROM p;
