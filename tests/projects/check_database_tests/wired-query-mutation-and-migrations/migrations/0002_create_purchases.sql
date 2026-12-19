-- boring:table {"name":"purchases","purpose":"Keep the historical sale price","facts":["apple_id","price"],"derived":[],"references":[]}
CREATE TABLE purchases (apple_id bigint PRIMARY KEY, price integer NOT NULL);
