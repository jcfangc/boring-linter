-- boring:table {"name":"orders","purpose":"Store buyer totals","facts":["buyer"],"derived":["total"],"references":["buyer"]}
-- boring:table {"name":"orders","purpose":"Store raw orders","facts":["buyer","total"],"derived":[],"references":[]}
CREATE TABLE orders (
    buyer bigint NOT NULL,
    total bigint NOT NULL
);
