use crate::error::Error;
use crate::executions::infrastructure::vm::launcher::launch_response::LaunchResponse;
use std::io::{BufRead, BufReader, Read};

pub fn read_launch_response(input: impl Read) -> Result<LaunchResponse, Error> {
    let mut line = Vec::new();
    BufReader::new(input.take(1024)).read_until(b'\n', &mut line)?;
    if !line.ends_with(b"\n") {
        return Err("Incomplete or oversized launcher response".into());
    }
    Ok(serde_json::from_slice(&line)?)
}
