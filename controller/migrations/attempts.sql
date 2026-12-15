CREATE TABLE IF NOT EXISTS attempts (
    id TEXT PRIMARY KEY NOT NULL,
    fingerprint BLOB NOT NULL,
    response BLOB
);
