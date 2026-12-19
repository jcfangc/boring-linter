WITH apples AS (SELECT * FROM base)
SELECT * FROM (WITH apples AS (SELECT * FROM apples) SELECT * FROM apples) x;
