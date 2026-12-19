SELECT a.id FROM apples AS a JOIN purchases AS p ON a.id = p.apple_id;
SELECT a.id FROM apples AS a WHERE EXISTS (SELECT 1 FROM purchases WHERE apple_id = a.id);
