use crate::error::Error;
use crate::settings::jailer_limits::JailerLimits;
use fctools::vmm::arguments::jailer::JailerArguments;
use fctools::vmm::arguments::{VmmApiSocket, VmmArguments, VmmLogLevel};
use fctools::vmm::executor::jailed::{FlatVirtualPathResolver, JailedVmmExecutor};
use fctools::vmm::id::VmmId;
use std::path::Path;

pub fn jailed_executor(
    jail: &Path,
    limits: &JailerLimits,
) -> Result<JailedVmmExecutor<FlatVirtualPathResolver>, Error> {
    // set the id of the vm instance
    let args = JailerArguments::new(VmmId::new("execution")?)
        // set the base directory
        .chroot_base_dir(jail)
        // limit the firecracker process
        .max_fd_limit(limits.max_fds.get())
        .max_file_size_limit(limits.max_file_size_bytes.get());
    Ok(JailedVmmExecutor::new(
        // disable http api, log only errors
        VmmArguments::new(VmmApiSocket::Disabled).log_level(VmmLogLevel::Error),
        args,
        FlatVirtualPathResolver,
    ))
}
