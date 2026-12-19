-- boring:table {"name":"buyers","purpose":"Assign a ticket to a buyer.","facts":["ticket"],"derived":[],"references":[]}
-- boring:table {"name":"receipts","purpose":"Record the receipt issued to a buyer.","facts":["number","trace_id","purchaser"],"derived":[],"references":[]}
CREATE TABLE buyers (ticket bigint PRIMARY KEY);
CREATE TABLE receipts (
    number bigint PRIMARY KEY,
    trace_id uuid NOT NULL,
    purchaser bigint NOT NULL
);
