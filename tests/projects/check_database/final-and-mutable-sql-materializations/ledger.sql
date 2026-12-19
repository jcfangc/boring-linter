-- boring:table {"name":"ledger","purpose":"Record frozen entries","facts":["id","net"],"derived":["gross"],"references":[]}
-- boring:materialization {"name":"ledger.gross","final":"Closing prevents later changes to recorded tax and net."}
-- boring:materialization {"name":"daily","why":"Dashboard reads","maintain":"Refresh nightly","invalidate":"Invalidate after corrections","rebuild":"Replay ledger entries"}
CREATE TABLE ledger (
    id BIGINT PRIMARY KEY,
    net BIGINT NOT NULL,
    gross BIGINT NOT NULL
);
CREATE MATERIALIZED VIEW daily AS SELECT sum(gross) FROM ledger;
