CREATE TABLE IF NOT EXISTS attempts (
    id UUID PRIMARY KEY,
    fingerprint BYTEA NOT NULL CHECK (octet_length(fingerprint) = 32),
    response BYTEA
);

GRANT SELECT, INSERT, UPDATE (response) ON attempts TO vm_controller;
