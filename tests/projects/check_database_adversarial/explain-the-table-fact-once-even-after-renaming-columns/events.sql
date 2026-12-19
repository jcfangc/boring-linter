-- boring:table {"name":"signals","purpose":"Store device observations with the original request token.","facts":["status","is_live","request_id"],"derived":[],"references":[]}
-- boring:table {"name":"arrivals","purpose":"Store each arriving ticket.","facts":["ticket"],"derived":[],"references":[]}
CREATE TABLE signals (status text NOT NULL, is_live boolean NOT NULL, request_id uuid PRIMARY KEY);
CREATE TABLE arrivals (ticket uuid PRIMARY KEY);
CREATE TABLE departures (ticket uuid PRIMARY KEY);
