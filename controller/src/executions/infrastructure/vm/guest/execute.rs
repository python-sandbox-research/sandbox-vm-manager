use crate::error::Error;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

pub fn execute(mut guest: UnixStream, payload: &str) -> Result<Vec<u8>, Error> {
    guest.set_write_timeout(Some(Duration::from_secs(2)))?;
    guest.set_read_timeout(Some(Duration::from_secs(8)))?;
    writeln!(guest, "{payload}")?;

    let mut frame = Vec::new();
    BufReader::new(guest.take(1024 * 1024)).read_until(b'\n', &mut frame)?;
    Ok(frame)
}
