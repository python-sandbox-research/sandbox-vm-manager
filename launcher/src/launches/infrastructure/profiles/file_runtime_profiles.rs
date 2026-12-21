use crate::error::Error;
use crate::launches::application::ports::runtime_profiles::RuntimeProfiles;
use crate::launches::domain::runtime::{runtime_id::RuntimeId, runtime_profile::RuntimeProfile};
use std::io::ErrorKind;
use std::path::Path;
use tokio::fs;

pub struct FileRuntimeProfiles;

impl RuntimeProfiles for FileRuntimeProfiles {
    async fn load(&self, runtime: &RuntimeId) -> Result<Option<RuntimeProfile>, Error> {
        // find the runtime profile for the host architecture, language and version
        // e.g. /vm/profiles/aarch64/python/3.13
        let path = Path::new("/vm/profiles")
            .join(std::env::consts::ARCH)
            .join(runtime.language())
            .join(runtime.version());
        // reject symlinks to prevent profile path substitution
        match fs::canonicalize(&path).await {
            Ok(actual) if actual != path => return Err("Invalid profile path".into()),
            // the requested runtime isn't installed on this host
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
            Ok(_) => {}
        }
        // the profile contains two paths:
        // first line - guest kernel
        // second line - root filesystem with the requested runtime
        let contents = fs::read_to_string(path).await?;
        let mut lines = contents.lines();
        let kernel = lines.next().ok_or("Incomplete VM profile")?.to_owned();
        let rootfs = lines.next().ok_or("Incomplete VM profile")?.to_owned();
        Ok(Some(RuntimeProfile { kernel, rootfs }))
    }
}
