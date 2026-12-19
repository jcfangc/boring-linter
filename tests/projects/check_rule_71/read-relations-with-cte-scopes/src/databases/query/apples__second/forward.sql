WITH first AS (SELECT * FROM second), second AS (SELECT * FROM apples)
SELECT * FROM first;
