use crate::Error;
use crate::application::ports::VmLauncher;
use crate::domain::runtime::RuntimeProfile;
use crate::infrastructure::firecracker::MicroVm;
use crate::infrastructure::firecracker::jailer::{OWNERSHIP, executor_context, jailed_executor};
use crate::infrastructure::firecracker::register_artifact::register_artifact;
use crate::infrastructure::firecracker::write_boot_config::write_boot_config;
use crate::settings::JailerLimits;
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

        Ok(MicroVm {
            process,
            listener,
            jail,
        })
    }
}
