use crate::Error;
use crate::execution::{channel::channel, output::Output, request::Request};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

pub fn run(request: &Request) -> Result<Output, Error> {
    if !request.supported() {
        return Ok(Output::failure("Unsupported runtime or invalid source"));
    }
    let payload = serde_json::to_vec(&serde_json::json!({
        "version": request.version, "code": request.code,
    }))?;
    if payload.len() >= 256 * 1024 {
        return Ok(Output::failure("Guest request too large"));
    }
    let mut control = UnixStream::connect("/run/launcher/control.sock")?;
    control.set_read_timeout(Some(Duration::from_secs(22)))?;
    control.set_write_timeout(Some(Duration::from_secs(2)))?;
    control.write_all(request.version.as_bytes())?;
    let mut guest = channel(&control)?;
    guest.set_write_timeout(Some(Duration::from_secs(2)))?;
    guest.set_read_timeout(Some(Duration::from_secs(8)))?;
    guest.write_all(&payload)?;
    guest.write_all(b"\n")?;
    let mut frame = Vec::new();
    BufReader::new(guest.take(1024 * 1024)).read_until(b'\n', &mut frame)?;
    control.write_all(b"1")?;
    let mut stopped = [0];
    control.read_exact(&mut stopped)?;
    if stopped != *b"1" || !frame.ends_with(b"\n") {
        return Err("Incomplete VM execution".into());
    }
    let result: Output = serde_json::from_slice(&frame)?;
    if !result.valid() {
        return Err("Invalid guest output".into());
    }
    Ok(result)
}
