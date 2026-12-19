-- boring:table {"name":"accounts","purpose":"Identify accounts within their tenant.","facts":["tenant","number"],"derived":[],"references":[]}
-- boring:table {"name":"invoices","purpose":"Bill the tenant account through a channel.","facts":["invoice_no","tenant_id","account_id","channel_id"],"derived":[],"references":["tenant_id","account_id","channel_id"]}
CREATE TABLE accounts (tenant bigint, number bigint, PRIMARY KEY (tenant, number));
CREATE TABLE invoices (
    tenant_id bigint,
    account_id bigint,
    channel_id bigint,
    invoice_no bigint,
    CONSTRAINT invoice_pk PRIMARY KEY (tenant_id, account_id, invoice_no),
    CONSTRAINT account_fk FOREIGN KEY (tenant_id, account_id)
        REFERENCES accounts (tenant, number)
);
