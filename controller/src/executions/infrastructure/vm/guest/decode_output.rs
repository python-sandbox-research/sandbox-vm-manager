use crate::error::Error;
use crate::executions::domain::execution::output::Output;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GuestOutput {
    stdout: String,
    stderr: String,
    exit_code: i32,
}

pub fn decode_output(frame: &[u8]) -> Result<Output, Error> {
    if !frame.ends_with(b"\n") {
        return Err("Incomplete VM execution".into());
    }
    let guest: GuestOutput = serde_json::from_slice(frame)?;
    let output = Output {
        stdout: guest.stdout,
        stderr: guest.stderr,
        exit_code: guest.exit_code,
    };
    if !output.valid() {
        return Err("Invalid guest output".into());
    }
    Ok(output)
}
