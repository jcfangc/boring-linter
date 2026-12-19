/* Example /* a nested comment */
CREATE MATERIALIZED VIEW historical AS SELECT 1 AS id;
*/
SELECT $sample$
BEGIN;
CREATE TABLE example (status text);
COMMIT;
$sample$ AS example;
-- boring:reason[59] Nightly reporting refreshes the account summary.
CREATE MATERIALIZED VIEW daily AS SELECT count(*) AS total FROM accounts;
  -- boring:reason[59] Nightly reporting refreshes the invoice summary.
CREATE MATERIALIZED VIEW billed AS SELECT count(*) AS total FROM invoices;
-- boring:reason[59]
CREATE MATERIALIZED VIEW shipped AS SELECT count(*) AS total FROM shipments;
