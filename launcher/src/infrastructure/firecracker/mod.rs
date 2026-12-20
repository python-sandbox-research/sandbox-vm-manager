mod firecracker_launcher;
mod jailer;
mod register_artifact;
mod write_boot_config;

pub use firecracker_launcher::FirecrackerLauncher;

use crate::Error;
use crate::application::ports::RunningVm;
use fctools::runtime::tokio::TokioRuntime;
use fctools::vmm::executor::process_handle::ProcessHandle;
use std::time::Duration;
use tempfile::TempDir;
use tokio::net::{UnixListener, UnixStream};
use tokio::time::timeout;

pub struct MicroVm {
    process: ProcessHandle<TokioRuntime>,
    listener: UnixListener,
    jail: TempDir,
}

impl RunningVm<UnixStream> for MicroVm {
    async fn wait_for_guest(&mut self) -> Result<UnixStream, Error> {
        tokio::select! {
            result = timeout(Duration::from_secs(15), self.listener.accept()) => Ok(result??.0),
            status = self.process.wait() => Err(format!("VM exited during boot: {}", status?).into()),
        }
    }

    async fn stop(mut self) -> Result<(), Error> {
        if self.process.try_wait()?.is_none() {
            self.process.send_sigkill()?;
            self.process.wait().await?;
        }
        self.jail.close()?;
        Ok(())
    }
}
