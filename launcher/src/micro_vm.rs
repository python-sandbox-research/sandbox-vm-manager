use crate::{Error, guest_channel::guest_channel, prepare::prepare};
use fctools::process_spawner::DirectProcessSpawner;
use fctools::runtime::tokio::TokioRuntime;
use fctools::vmm::arguments::jailer::JailerArguments;
use fctools::vmm::arguments::{VmmApiSocket, VmmArguments, VmmLogLevel};
use fctools::vmm::executor::jailed::{FlatVirtualPathResolver, JailedVmmExecutor};
use fctools::vmm::executor::process_handle::ProcessHandle;
use fctools::vmm::executor::{VmmExecutor, VmmExecutorContext};
use fctools::vmm::id::VmmId;
use fctools::vmm::installation::VmmInstallation;
use fctools::vmm::ownership::VmmOwnershipModel;
use std::time::Duration;
use tempfile::TempDir;
use tokio::io::AsyncReadExt;
use tokio::net::{UnixListener, UnixStream};
use tokio::time::timeout;

pub struct MicroVm {
    process: ProcessHandle<TokioRuntime>,
    listener: UnixListener,
    jail: TempDir,
}

impl MicroVm {
    pub async fn start(version: &str) -> Result<Self, Error> {
        let jail = tempfile::Builder::new()
            .prefix("sandbox-")
            .tempdir_in("/var/tmp")?;
        let context = VmmExecutorContext {
            installation: VmmInstallation::new(
                "/vm/bin/firecracker",
                "/vm/bin/jailer",
                "/vm/bin/snapshot-editor",
            ),
            process_spawner: DirectProcessSpawner,
            runtime: TokioRuntime,
            ownership_model: VmmOwnershipModel::Downgraded {
                uid: 30001,
                gid: 30001,
            },
            resources: &[],
        };
        let args = JailerArguments::new(VmmId::new("execution")?)
            .chroot_base_dir(jail.path())
            .max_fd_limit(128)
            .max_file_size_limit(1024 * 1024);
        let executor = JailedVmmExecutor::new(
            VmmArguments::new(VmmApiSocket::Disabled).log_level(VmmLogLevel::Error),
            args,
            FlatVirtualPathResolver,
        );
        executor
            .prepare(context.clone())
            .await
            .map_err(|e| e.to_string())?;
        let root = executor.resolve_effective_path(&context.installation, "/".into());
        prepare(&root, version).await?;
        let listener = UnixListener::bind(root.join("guest.sock_5000"))?;
        let process = executor
            .invoke(context, Some("/boot.json".into()))
            .await
            .map_err(|e| e.to_string())?;
        Ok(Self {
            process,
            listener,
            jail,
        })
    }

    pub async fn serve(&mut self, control: &mut UnixStream) -> Result<(), Error> {
        let guest = tokio::select! {
            result = timeout(Duration::from_secs(15), self.listener.accept()) => result??.0,
            status = self.process.wait() => return Err(format!("VM exited during boot: {}",status?).into()),
            _ = control.read_u8() => return Err("Launch cancelled".into()),
        };
        guest_channel(control, &guest)?;
        drop(guest);
        timeout(Duration::from_secs(10), control.read_u8()).await??;
        Ok(())
    }

    pub async fn stop(mut self) -> Result<(), Error> {
        if self.process.try_wait()?.is_none() {
            self.process.send_sigkill()?;
            self.process.wait().await?;
        }
        self.jail.close()?;
        Ok(())
    }
}
