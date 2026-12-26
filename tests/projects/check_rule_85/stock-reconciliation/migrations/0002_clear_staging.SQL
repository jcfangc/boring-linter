-- Clear obsolete import buffers.
TRUNCATE
    TABLE stock_feed, stock_errors RESTART IDENTITY CASCADE;
-- boring:reason[85] All pre-import data is obsolete and only the staging table is cleared.
TRUNCATE TABLE
    ONLY stock_feed;
TRUNCATE stock_feed; TRUNCATE stock_errors;
