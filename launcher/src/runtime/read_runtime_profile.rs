use crate::launch_request::LaunchRequest;
use crate::{Error, runtime::RuntimeProfile};
use std::io::ErrorKind;
use std::path::Path;
use tokio::fs;

pub async fn read_runtime_profile(
    request: &LaunchRequest,
) -> Result<Option<RuntimeProfile>, Error> {
    let path = Path::new("/vm/profiles")
        .join(std::env::consts::ARCH)
        .join(&request.language)
        .join(&request.version);
    match fs::canonicalize(&path).await {
        Ok(actual) if actual != path => return Err("Invalid profile path".into()),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
        Ok(_) => {}
    }
    let contents = fs::read_to_string(path).await?;
    let mut lines = contents.lines();
    let kernel = lines.next().ok_or("Incomplete VM profile")?.to_owned();
    let rootfs = lines.next().ok_or("Incomplete VM profile")?.to_owned();
    Ok(Some(RuntimeProfile { kernel, rootfs }))
}
