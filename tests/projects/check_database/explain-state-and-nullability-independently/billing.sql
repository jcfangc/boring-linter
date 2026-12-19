-- boring:table {"name":"billing","purpose":"Store provider decisions","facts":["id","external_state","is_approved","account_id"],"derived":[],"references":["account_id"]}
CREATE TABLE billing (
    id BIGINT PRIMARY KEY,
    -- boring:reason[56] Provider state is supplied externally.
    -- boring:reason[54] Missing until the first callback.
    external_state TEXT,
    -- boring:reason[56] The local decision belongs here.
    is_approved BOOLEAN,
    account_id BIGINT NOT NULL REFERENCES accounts(id)
);
-- boring:reason[58] Transfer debit and credit commit together.
BEGIN;
COMMIT;
