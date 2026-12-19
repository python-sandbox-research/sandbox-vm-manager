use crate::launch_request::LaunchRequest;
use std::io::{Error, ErrorKind};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt};

const MAX_LINE_BYTES: u64 = 1024;

pub async fn read_launch_request(
    input: &mut (impl AsyncBufRead + Unpin),
) -> Result<LaunchRequest, Error> {
    let mut line = Vec::new();
    input
        .take(MAX_LINE_BYTES)
        .read_until(b'\n', &mut line)
        .await?;
    if !line.ends_with(b"\n") {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "Incomplete or oversized launch request",
        ));
    }
    let request: LaunchRequest = serde_json::from_slice(&line)?;
    if !request.valid() {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "Invalid runtime identifier",
        ));
    }
    Ok(request)
}
