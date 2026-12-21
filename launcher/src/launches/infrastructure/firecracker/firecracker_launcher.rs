use super::jailer::executor_context::{OWNERSHIP, executor_context};
use super::jailer::jailed_executor::jailed_executor;
use crate::error::Error;
use crate::launches::application::ports::vm_launcher::VmLauncher;
use crate::launches::domain::runtime::runtime_profile::RuntimeProfile;
use crate::launches::infrastructure::firecracker::micro_vm::MicroVm;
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
        let jail = tempfile::Builder::new()
            .prefix("sandbox-")
            .tempdir_in("/var/tmp")?;
        let mut system = ResourceSystem::new(DirectProcessSpawner, TokioRuntime, OWNERSHIP);
        let resources = [
            register_artifact(&mut system, &profile.kernel, "vmlinux").await?,
            register_artifact(&mut system, &profile.rootfs, "rootfs.ext4").await?,
        ];
        let context = executor_context(&resources);
        let executor = jailed_executor(jail.path(), &self.limits)?;

        executor.prepare(context.clone()).await?;
        system.synchronize().await?;
        let root = executor.resolve_effective_path(&context.installation, "/".into());
        write_boot_config(&root, &resources).await?;
        let listener = UnixListener::bind(root.join("guest.sock_5000"))?;
        let process = executor.invoke(context, Some("/boot.json".into())).await?;

        Ok(MicroVm {
            process,
            listener,
            jail,
        })
    }
}
