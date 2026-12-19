CREATE TABLE sequences (
    a smallserial,
    b SERIAL,
    c BigSerial,
    d serial2,
    e serial4,
    f serial8,
    g "serial",
    h "Serial",
    i custom.serial,
    j integer DEFAULT 1
);
