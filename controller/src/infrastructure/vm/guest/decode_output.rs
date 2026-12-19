use crate::Error;
use crate::domain::execution::Output;

pub fn decode_output(frame: &[u8]) -> Result<Output, Error> {
    if !frame.ends_with(b"\n") {
        return Err("Incomplete VM execution".into());
    }
    let output: Output = serde_json::from_slice(frame)?;
    if !output.valid() {
        return Err("Invalid guest output".into());
    }
    Ok(output)
}
