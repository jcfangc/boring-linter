-- boring:table {"name":"stock","purpose":"Record inventory observations.","facts":["item","observed_at"],"derived":[],"references":[]}
CREATE TABLE stock (observed_at timestamp NOT NULL, item int PRIMARY KEY);
