use crate::error::Error;
use crate::launches::application::ports::runtime_profiles::RuntimeProfiles;
use crate::launches::domain::runtime::{runtime_id::RuntimeId, runtime_profile::RuntimeProfile};
use std::io::ErrorKind;
use std::path::Path;
use tokio::fs;

pub struct FileRuntimeProfiles;

impl RuntimeProfiles for FileRuntimeProfiles {
    async fn load(&self, runtime: &RuntimeId) -> Result<Option<RuntimeProfile>, Error> {
        let path = Path::new("/vm/profiles")
            .join(std::env::consts::ARCH)
            .join(runtime.language())
            .join(runtime.version());
        // Each profile must resolve to its exact architecture/language/version path.
        match fs::canonicalize(&path).await {
            Ok(actual) if actual != path => return Err("Invalid profile path".into()),
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
            Ok(_) => {}
        }
        let contents = fs::read_to_string(path).await?;
        // Profiles contain the kernel path followed by the root filesystem path.
        let mut lines = contents.lines();
        let kernel = lines.next().ok_or("Incomplete VM profile")?.to_owned();
        let rootfs = lines.next().ok_or("Incomplete VM profile")?.to_owned();
        Ok(Some(RuntimeProfile { kernel, rootfs }))
    }
}
