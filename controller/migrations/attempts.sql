CREATE TABLE IF NOT EXISTS attempts (
    id UUID PRIMARY KEY,
    fingerprint BYTEA NOT NULL CHECK (octet_length(fingerprint) = 32),
    response BYTEA
);

GRANT SELECT, INSERT, UPDATE (response) ON attempts TO vm_controller;

CREATE TABLE IF NOT EXISTS execution_inbox (
    attempt_id UUID PRIMARY KEY,
    payload BYTEA NOT NULL,
    received_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX IF NOT EXISTS execution_inbox_ready ON execution_inbox (received_at, attempt_id);

CREATE TABLE IF NOT EXISTS result_outbox (
    attempt_id UUID PRIMARY KEY REFERENCES attempts(id),
    available_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX IF NOT EXISTS result_outbox_ready ON result_outbox (available_at, attempt_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON execution_inbox TO vm_controller;
GRANT SELECT, INSERT, UPDATE (available_at), DELETE ON result_outbox TO vm_controller;
