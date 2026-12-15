use crate::Error;
use crate::execution::{attempt::Attempt, request::Request};
use rusqlite::{Connection, OpenFlags, params};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::path::Path;
use uuid::Uuid;

pub struct Journal {
    db: Connection,
    _lock: File,
}

impl Journal {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        let lock = File::open(path.as_ref())?;
        lock.try_lock()?;
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        Ok(Self { db, _lock: lock })
    }

    pub fn claim(&mut self, request: &Request) -> Result<Attempt, Error> {
        let attempt = request.attempt_id.to_string();
        let fingerprint = Sha256::digest(serde_json::to_vec(request)?);
        let inserted = self.db.execute(
            "INSERT INTO attempts (id, fingerprint) VALUES (?1, ?2) ON CONFLICT(id) DO NOTHING",
            params![attempt, fingerprint.as_slice()],
        )?;
        if inserted == 1 {
            return Ok(Attempt::New);
        }
        let (stored, response): (Vec<u8>, Option<Vec<u8>>) = self.db.query_row(
            "SELECT fingerprint, response FROM attempts WHERE id = ?1",
            [&attempt],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        if stored != fingerprint.as_slice() {
            return Ok(Attempt::Conflict);
        }
        Ok(response.map_or(Attempt::Interrupted, Attempt::Finished))
    }

    pub fn finish(&mut self, id: Uuid, response: &[u8]) -> Result<(), Error> {
        let updated = self.db.execute(
            "UPDATE attempts SET response = ?1 WHERE id = ?2 AND response IS NULL",
            params![response, id.to_string()],
        )?;
        if updated != 1 {
            return Err("Missing or finished execution attempt".into());
        }
        Ok(())
    }
}
