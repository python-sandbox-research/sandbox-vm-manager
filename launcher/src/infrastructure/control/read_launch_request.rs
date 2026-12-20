use crate::domain::runtime::LaunchRequest;
use std::io::{Error, ErrorKind};
use std::time::Duration;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt};
use tokio::time::timeout;

const MAX_LINE_BYTES: u64 = 1024;

pub async fn read_launch_request<R: AsyncBufRead + Unpin>(
    input: &mut R,
) -> Result<LaunchRequest, Error> {
    // read data from unix socket
    let mut line = Vec::new();
    let mut input = input.take(MAX_LINE_BYTES);
    timeout(Duration::from_secs(2), input.read_until(b'\n', &mut line)).await??;
    if !line.ends_with(b"\n") {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "Incomplete or oversized launch request",
        ));
    }
    // then validate
    let request: LaunchRequest = serde_json::from_slice(&line)?;
    if !request.valid() {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "Invalid runtime identifier",
        ));
    }
    Ok(request)
}
