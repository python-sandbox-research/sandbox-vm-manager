use crate::error::Error;
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::time::Duration;

pub fn request_launch(language: &str, version: &str) -> Result<UnixStream, Error> {
    let launch = serde_json::json!({ "language": language, "version": version });
    let mut control = UnixStream::connect("/run/launcher/control.sock")?;
    control.set_read_timeout(Some(Duration::from_secs(22)))?;
    control.set_write_timeout(Some(Duration::from_secs(2)))?;
    writeln!(control, "{launch}")?;
    Ok(control)
}
