use crate::launches::domain::runtime::runtime_id::{RuntimeId, runtime_id};
use serde::Deserialize;
use std::io::{Error, ErrorKind};
use std::time::Duration;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt};
use tokio::time::timeout;

const MAX_LINE_BYTES: u64 = 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LaunchRequest {
    language: String,
    version: String,
}

pub async fn read_launch_request<R: AsyncBufRead + Unpin>(
    input: &mut R,
) -> Result<RuntimeId, Error> {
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
    runtime_id(request.language, request.version)
        .map_err(|error| Error::new(ErrorKind::InvalidData, error))
}
