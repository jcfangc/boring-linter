-- boring:table {"name":"signals","purpose":"Record device readings","facts":["id","state"],"derived":[],"references":[]}
CREATE TABLE signals (id bigint PRIMARY KEY, state text NOT NULL);
