use super::jailer::executor_context::{OWNERSHIP, executor_context};
use super::jailer::jailed_executor::jailed_executor;
use crate::error::Error;
use crate::launches::application::ports::vm_launcher::VmLauncher;
use crate::launches::domain::runtime::runtime_profile::RuntimeProfile;
use crate::launches::infrastructure::firecracker::micro_vm::{MicroVm, micro_vm};
use crate::launches::infrastructure::firecracker::register_artifact::register_artifact;
use crate::launches::infrastructure::firecracker::write_boot_config::write_boot_config;
use crate::settings::jailer_limits::JailerLimits;
use fctools::process_spawner::DirectProcessSpawner;
use fctools::runtime::tokio::TokioRuntime;
use fctools::vmm::executor::VmmExecutor;
use fctools::vmm::resource::system::ResourceSystem;
use tokio::net::{UnixListener, UnixStream};

pub struct FirecrackerLauncher {
    pub limits: JailerLimits,
}

impl VmLauncher for FirecrackerLauncher {
    type Guest = UnixStream;
    type Vm = MicroVm;

    async fn start(&self, profile: &RuntimeProfile) -> Result<MicroVm, Error> {
        // for each microvm instance create unique directory to prevent conflicts etc
        let jail = tempfile::Builder::new()
            .prefix("sandbox-")
            .tempdir_in("/var/tmp")?;
        // create file resource manager for microvm instance
        let mut system = ResourceSystem::new(DirectProcessSpawner, TokioRuntime, OWNERSHIP);
        // register kernel and rootfs
        let resources = [
            register_artifact(&mut system, &profile.kernel, "vmlinux").await?,
            register_artifact(&mut system, &profile.rootfs, "rootfs.ext4").await?,
        ];
        // prepare context
        let context = executor_context(&resources);
        // prepare jailer
        let executor = jailed_executor(jail.path(), &self.limits)?;

        // prepare the jail environment and start copying the kernel and rootfs
        executor.prepare(context.clone()).await?;
        // wait until all stuff will be ready
        system.synchronize().await?;
        // resolve the host path that will become the root directory inside the jail
        let root = executor.resolve_effective_path(&context.installation, "/".into());
        // write the boot config specifying how many vCPUs and how much memory to allocate to the microVM
        write_boot_config(&root, &resources).await?;
        // open socket for guest vm
        let listener = UnixListener::bind(root.join("guest.sock_5000"))?;
        // launch firecracker through the jailer
        let process = executor.invoke(context, Some("/boot.json".into())).await?;

        Ok(micro_vm(process, listener, jail))
    }
}
