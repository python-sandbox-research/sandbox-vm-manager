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
    let args = JailerArguments::new(VmmId::new("execution")?)
        .chroot_base_dir(jail)
        .max_fd_limit(limits.max_fds.get())
        .max_file_size_limit(limits.max_file_size_bytes.get());
    Ok(JailedVmmExecutor::new(
        VmmArguments::new(VmmApiSocket::Disabled).log_level(VmmLogLevel::Error),
        args,
        FlatVirtualPathResolver,
    ))
}
